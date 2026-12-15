use crate::commands::run_multi_value;
use crate::config::AppConfig;
use lofty::tag::ItemKey;
use std::error::Error;

pub fn run(file_path: &str, args: Vec<String>) -> Result<(), Box<dyn Error>> {
    let config = AppConfig::load()?;
    run_multi_value(
        "title",
        "title",
        "Titles",
        ItemKey::TrackTitle,
        config.limits.max_titles,
        file_path,
        args,
    )
}
