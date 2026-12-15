use crate::commands::run_multi_value;
use crate::config::AppConfig;
use lofty::tag::ItemKey;
use std::error::Error;

pub fn run(file_path: &str, args: Vec<String>) -> Result<(), Box<dyn Error>> {
    let config = AppConfig::load()?;
    run_multi_value(
        "album",
        "album",
        "Albums",
        ItemKey::AlbumTitle,
        config.limits.max_albums,
        file_path,
        args,
    )
}
