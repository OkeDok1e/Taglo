use lofty::config::WriteOptions;
use lofty::file::TaggedFileExt;
use lofty::prelude::*;
use lofty::read_from_path;
use lofty::tag::{ItemKey, Tag};
use std::error::Error;
use std::path::Path;

pub fn run(file_path: &str, new_album: Option<String>) -> Result<(), Box<dyn Error>> {
    let path = Path::new(file_path);
    let mut tagged_file = read_from_path(path)?;

    let current_album = tagged_file
        .primary_tag()
        .or_else(|| tagged_file.first_tag())
        .and_then(|tag| tag.get_string(ItemKey::AlbumTitle))
        .unwrap_or("<none>");

    println!("File: {}", path.display());
    println!("Current album: {}", current_album);

    if let Some(album) = new_album {
        let tag_type = tagged_file.primary_tag_type();

        if tagged_file.tag(tag_type).is_none() {
            tagged_file.insert_tag(Tag::new(tag_type));
        }

        if let Some(tag) = tagged_file.tag_mut(tag_type) {
            let trimmed = album.trim();
            if trimmed.is_empty() {
                tag.remove_key(ItemKey::AlbumTitle);
            } else {
                tag.insert_text(ItemKey::AlbumTitle, trimmed.to_string());
            }
        }

        tagged_file.save_to_path(path, WriteOptions::default())?;
        println!("Saved new album: {}", album.trim());
    }

    Ok(())
}
