use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::Duration;
use windows::Foundation::DateTime;
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSession,
    GlobalSystemMediaTransportControlsSessionManager,
    GlobalSystemMediaTransportControlsSessionMediaProperties,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus,
};
use windows::Storage::Streams::DataReader;
use windows::core::Error;

#[derive(Debug)]
pub struct Song {
    pub title: String,
    pub artist: String,
    pub album_title: Option<String>,
    pub album_artist: Option<String>,
    pub album_track_count: Option<u32>,
    pub track_number: Option<u32>,
    pub duration: Duration,
    pub timestamp: Duration,
    pub thumbnail: Option<Arc<[u8]>>,
    pub playing: bool,
    pub app_id: String,
}

#[derive(PartialEq)]
struct SongId {
    title: String,
    artist: String,
    album_title: Option<String>,
}

#[derive(Default)]
struct SessionState {
    last_id: Option<SongId>,
    thumbnail: Option<Arc<[u8]>>,
}

pub struct SongTracker {
    manager: GlobalSystemMediaTransportControlsSessionManager,
    states: HashMap<String, SessionState>,
}

impl SongTracker {
    pub fn new() -> Result<Self, Error> {
        let manager = GlobalSystemMediaTransportControlsSessionManager::RequestAsync()?.join()?;
        Ok(Self { manager, states: HashMap::new() })
    }

    pub fn update(&mut self) -> Result<Option<Vec<Song>>, Error> {
        let sessions = self.manager.GetSessions()?;
        let mut songs = Vec::new();
        let mut seen = HashSet::new();

        for session in sessions {
            let Ok(app_id) = session.SourceAppUserModelId() else { continue };
            let app_id = app_id.to_string_lossy();

            let state = self.states.entry(app_id.clone()).or_default();
            seen.insert(app_id.clone());

            // Une session en erreur ne doit pas empêcher les autres d'être lues
            if let Ok(song) = state.update(&session, app_id) {
                match song {
                    Some(song) => songs.push(song),
                    None => (),
                }
            }
        }

        // Oublie les sessions qui ont disparu (et libère leurs pochettes)
        self.states.retain(|id, _| seen.contains(id));
        if songs.is_empty() { return Ok(None); }
        Ok(Some(songs))
    }
}

impl SessionState {
    fn update(
        &mut self,
        session: &GlobalSystemMediaTransportControlsSession,
        app_id: String,
    ) -> Result<Option<Song>, Error> {
        let media_properties = match session.TryGetMediaPropertiesAsync() {
            Ok(async_result) => async_result.join()?,
            Err(_) => return Ok(None),
        };
        let timeline_properties = session.GetTimelineProperties()?;
        let playback_info = session.GetPlaybackInfo()?;

        let title = media_properties.Title()?.to_string_lossy();
        let artist = media_properties.Artist()?.to_string_lossy();
        let album_title = match media_properties.AlbumTitle() {
            Ok(t) if !t.is_empty() => Some(t.to_string_lossy()),
            _ => None,
        };

        let id = SongId {
            title: title.clone(),
            artist: artist.clone(),
            album_title: album_title.clone(),
        };
        if self.last_id.as_ref() != Some(&id) {
            self.thumbnail = read_thumbnail(&media_properties);
            self.last_id = Some(id);
        }
        // Recharger l'image si elle n'est pas encore chargée
        if self.thumbnail.is_none() {
            self.thumbnail = read_thumbnail(&media_properties);
        }

        let album_artist = match media_properties.AlbumArtist() {
            Ok(a) if !a.is_empty() => Some(a.to_string_lossy()),
            _ => None,
        };
        let album_track_count = match media_properties.AlbumTrackCount() {
            Ok(n) if n > 0 => Some(n as u32),
            _ => None,
        };
        let track_number = match media_properties.TrackNumber() {
            Ok(n) if n > 0 => Some(n as u32),
            _ => None,
        };

        let duration = ticks_to_duration(timeline_properties.EndTime()?.duration);
        let mut timestamp = ticks_to_duration(timeline_properties.Position()?.duration);
        let playing = playback_info.PlaybackStatus()?
            == GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing;

        if playing {
            let now = DateTime::now().ticks();
            let last_updated_time = timeline_properties.LastUpdatedTime()?.ticks();
            timestamp = timestamp + ticks_to_duration(now - last_updated_time);
            timestamp = timestamp.min(duration);
        }



        Ok(Some(Song {
            title,
            artist,
            album_title,
            album_artist,
            album_track_count,
            track_number,
            duration,
            timestamp,
            thumbnail: self.thumbnail.clone(),
            playing,
            app_id,
        }))
    }
}

// 1 tick Windows = 100 ns, donc 10 ticks = 1 µs
fn ticks_to_duration(ticks: i64) -> Duration {
    Duration::from_micros(ticks.max(0) as u64 / 10)
}

fn read_thumbnail(
    media_properties: &GlobalSystemMediaTransportControlsSessionMediaProperties,
) -> Option<Arc<[u8]>> {
    let stream = media_properties.Thumbnail().ok()?.OpenReadAsync().ok()?.join().ok()?;

    let size = u32::try_from(stream.Size().ok()?).ok()?;
    if size == 0 {
        return None;
    }

    let reader = DataReader::CreateDataReader(&stream).ok()?;
    let loaded = reader.LoadAsync(size).ok()?.join().ok()?;

    let mut bytes = vec![0u8; loaded as usize];
    reader.ReadBytes(&mut bytes).ok()?;

    Some(Arc::from(bytes))
}