use windows::Media::Control::GlobalSystemMediaTransportControlsSessionManager;

fn main() {
    println!("Hello, SMTC!");
    run();
}

fn run() -> bool {
    let Ok(manager) = GlobalSystemMediaTransportControlsSessionManager::RequestAsync().unwrap().join() else {
        println!("Failed to get GlobalSystemMediaTransportControlsSessionManager");
        return false;
    };

    let session = manager.GetCurrentSession().unwrap();

    let Ok(media_properties) = session.TryGetMediaPropertiesAsync().unwrap().join() else {
        println!("Failed to get media properties");
        return false;
    };

    let title = media_properties.Title().unwrap();
    let author = media_properties.Artist().unwrap();

    println!("Title: {:?}", title);
    println!("Author: {:?}", author);

    return true;
}