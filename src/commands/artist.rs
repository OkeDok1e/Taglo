use crate::commands::run_multi_value;
use crate::config::AppConfig;
use lofty::tag::ItemKey;
use std::error::Error;

pub fn run(file_path: &str, args: Vec<String>) -> Result<(), Box<dyn Error>> {
    let config = AppConfig::load()?;
    run_multi_value(
        "artist",
        "artist",
        "Artists",
        ItemKey::TrackArtist,
        config.limits.max_artists,
        file_path,
        args,
    )
}
