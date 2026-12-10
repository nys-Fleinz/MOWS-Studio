use mows_studio::SongTracker;
use std::{thread, time::Duration};

fn main() {
    let mut tracker = match SongTracker::new() {
        Ok(tracker) => tracker,
        Err(e) => {
            eprintln!("Impossible d'initialiser SMTC : {e}");
            return;
        }
    };
    loop {
        match tracker.update() {
            Ok(Some(songs)) => {
                for song in songs {
                    println!(
                        "[{}] {} - {}s / {}s | miniature : {} octets",
                        song.app_id,
                        song.title,
                        song.timestamp.as_secs(),
                        song.duration.as_secs(),
                        song.thumbnail.as_ref().map_or(0, |t| t.len()),
                    )
                }
            },
            Ok(None) => println!("Aucun média en cours."),
            Err(e) => println!("Erreur : {e}")
        }
        thread::sleep(Duration::from_secs(1));
    }
}