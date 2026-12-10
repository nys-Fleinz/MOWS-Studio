use std::time::Duration;
use windows::Media::Control::{GlobalSystemMediaTransportControlsSessionManager, GlobalSystemMediaTransportControlsSessionMediaProperties, GlobalSystemMediaTransportControlsSessionPlaybackStatus};
use windows::Storage::Streams::DataReader;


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
    pub thumbnail: Option<Vec<u8>>,
    pub playing: bool,
}

// 1 tick Windows = 100 ns, donc 10 ticks = 1 µs
fn ticks_to_duration(ticks: i64) -> Duration {
    Duration::from_micros(ticks.max(0) as u64 / 10)
}

pub fn get_current_song() -> Result<Option<Song>, windows::core::Error> {
    let manager = GlobalSystemMediaTransportControlsSessionManager::RequestAsync()?.join()?;

    let session = match manager.GetCurrentSession() {
        Ok(s) => s,
        Err(e) => {
            if e.code().is_ok() {
                return Ok(None);
            }
            return Err(e);
        }
    };

    let media_properties = session.TryGetMediaPropertiesAsync()?.join()?;
    let timeline_properties = session.GetTimelineProperties()?;
    let playback_info = session.GetPlaybackInfo()?;

    let title = media_properties.Title()?.to_string_lossy();
    let artist = media_properties.Artist()?.to_string_lossy();

    let album_title = match media_properties.AlbumTitle() {
        Ok(t) if !t.is_empty() => Some(t.to_string_lossy()),
        _ => None,
    };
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
    let timestamp = ticks_to_duration(timeline_properties.Position()?.duration);

    let playing = playback_info.PlaybackStatus()?
        == GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing;

    let thumbnail = read_thumbnail(&media_properties);

    let song = Song {
        title,
        artist,
        album_title,
        album_artist,
        album_track_count,
        track_number,
        duration,
        timestamp,
        playing,
        thumbnail,
    };

    Ok(Some(song))
}

fn read_thumbnail(
    media_properties: &GlobalSystemMediaTransportControlsSessionMediaProperties,
) -> Option<Vec<u8>> {
    let stream = media_properties.Thumbnail().ok()?.OpenReadAsync().ok()?.join().ok()?;

    let size = u32::try_from(stream.Size().ok()?).ok()?;
    if size == 0 {
        return None;
    }

    let reader = DataReader::CreateDataReader(&stream).ok()?;
    let loaded = reader.LoadAsync(size).ok()?.join().ok()?;

    let mut bytes = vec![0u8; loaded as usize];
    reader.ReadBytes(&mut bytes).ok()?;

    Some(bytes)
}