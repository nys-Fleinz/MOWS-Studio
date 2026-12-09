use std::time::Duration;
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSessionManager,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus,
};

#[derive(Debug)]
struct Song {
    title: String,
    artist: String,
    album_title: Option<String>,
    album_artist: Option<String>,
    album_track_count: Option<u32>,
    track_number: Option<u32>,
    duration: Duration,
    timestamp: Duration,
    playing: bool,
}

fn main() {
    println!("Hello, SMTC!");
    let current_song = match get_current_song() {
        Ok(song) => song,
        Err(e) => {
            println!("Error getting current song: {e}");
            return;
        }
    };

    println!("{current_song:#?}");
}

// 1 tick Windows = 100 ns, donc 10 ticks = 1 µs
fn ticks_to_duration(ticks: i64) -> Duration {
    Duration::from_micros(ticks.max(0) as u64 / 10)
}

fn get_current_song() -> Result<Option<Song>, windows::core::Error> {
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
    };

    Ok(Some(song))
}