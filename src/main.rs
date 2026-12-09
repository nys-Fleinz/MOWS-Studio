use std::time::Duration;
use windows::Media::Control::GlobalSystemMediaTransportControlsSessionManager;

#[derive(Debug)]
struct Song {
    title: String,
    artist: String,
    album_title: String,
    album_artist: String,
    album_track_count: u32,
    track_number: u32,
    duration: Duration,
    timestamp: Duration,
    playing: bool,
}

fn main() {
    println!("Hello, SMTC!");
    run().expect("Erreur récupération informations SMTC.");
}

fn run() -> windows::core::Result<()> {
    let manager = GlobalSystemMediaTransportControlsSessionManager::RequestAsync()?.join()?;

    let session = manager.GetCurrentSession()?;

    let media_properties = session.TryGetMediaPropertiesAsync()?.join()?;
    let timeline_properties = session.GetTimelineProperties()?;
    let playback_info = session.GetPlaybackInfo()?;


    let title = media_properties.Title()?.to_string_lossy();
    let artist = media_properties.Artist()?.to_string_lossy();
    let album_artist = media_properties.AlbumArtist()?.to_string_lossy();
    let album_title = media_properties.AlbumTitle()?.to_string_lossy();
    let album_track_count = media_properties.AlbumTrackCount()? as u32;
    let track_number = media_properties.TrackNumber()? as u32;

    // 10000000 est le nombre de tick windows par secondes
    let windows_ticks_s = 10000000;
    let end_time = timeline_properties.EndTime()?.duration / windows_ticks_s;
    let duration = Duration::from_secs(end_time as u64);
    let position = timeline_properties.Position()?.duration / windows_ticks_s;
    let timestamp = Duration::from_secs(position as u64);

    let playing = match playback_info.PlaybackStatus()?.0 {
        4 => true,
        _ => false,
    };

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

    println!("{song:?}");
    Ok(())
}