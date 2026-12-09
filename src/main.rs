use mows_studio::get_current_song;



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



