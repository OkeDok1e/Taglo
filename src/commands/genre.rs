use lofty::config::WriteOptions;
use lofty::file::TaggedFileExt;
use lofty::prelude::*;
use lofty::read_from_path;
use lofty::tag::{ItemKey, ItemValue, Tag, TagItem};
use std::error::Error;
use std::path::Path;

const MAX_GENRES: usize = 5;

fn read_genres(tag: &Tag) -> Vec<String> {
    tag.get_strings(ItemKey::Genre)
        .map(str::trim)
        .filter(|g| !g.is_empty())
        .map(ToOwned::to_owned)
        .collect()
}

fn write_genres(tag: &mut Tag, genres: &[String]) {
    tag.remove_key(ItemKey::Genre);
    for genre in genres.iter().take(MAX_GENRES) {
        tag.push(TagItem::new(
            ItemKey::Genre,
            ItemValue::Text(genre.clone()),
        ));
    }
}
pub fn run(file_path: &str, args: Vec<String>) -> Result<(), Box<dyn Error>> {
    let path = Path::new(file_path);
    let mut tagged_file = read_from_path(path)?;

    let mut genres = tagged_file
        .primary_tag()
        .or_else(|| tagged_file.first_tag())
        .map(read_genres)
        .unwrap_or_default();

    println!("File: {}", path.display());

    let arg_refs: Vec<&str> = args.iter().map(String::as_str).collect();

    match arg_refs.as_slice() {
        // 0 extra args: display all genres
        [] => {
            if genres.is_empty() {
                println!("Genres: <none>");
            } else {
                println!("Genres:");
                for (i, genre) in genres.iter().enumerate() {
                    println!("  {}. {}", i + 1, genre);
                }
            }
            return Ok(());
        }

        // 1 extra arg: add a new genre (up to MAX_GENRES)
        [new_genre] => {
            let trimmed = new_genre.trim();
            if trimmed.is_empty() {
                return Err("New genre cannot be empty.".into());
            }
            if genres.len() >= MAX_GENRES {
                return Err(format!("Cannot add genre: already at max of {MAX_GENRES}.").into());
            }
            if genres.iter().any(|g| g.eq_ignore_ascii_case(trimmed)) {
                println!("Genre already exists: {}", trimmed);
                return Ok(());
            }

            genres.push(trimmed.to_string());
            println!("Added genre: {}", trimmed);
        }

        // 2 extra args starting with `delete` or `remove` (must come before `[prev, new]`)
        ["delete" | "remove", target] => {
            let trimmed = target.trim();
            if trimmed.is_empty() {
                return Err("Specify a genre name or 1-based index to delete.".into());
            }

            if let Ok(index) = trimmed.parse::<usize>() {
                if index == 0 || index > genres.len() {
                    return Err(format!("Genre index out of range: {index}").into());
                }
                let removed = genres.remove(index - 1);
                println!("Removed genre: {}", removed);
            } else {
                let pos = genres
                    .iter()
                    .position(|g| g.eq_ignore_ascii_case(trimmed))
                    .ok_or_else(|| format!("Genre not found: {}", trimmed))?;
                let removed = genres.remove(pos);
                println!("Removed genre: {}", removed);
            }
        }

        // 2 extra args: replace `prev` with `new`
        [prev_genre, new_genre] => {
            let prev_trimmed = prev_genre.trim();
            let new_trimmed = new_genre.trim();

            let pos = genres
                .iter()
                .position(|g| g.eq_ignore_ascii_case(prev_trimmed))
                .ok_or_else(|| format!("Genre not found: {}", prev_trimmed))?;

            if new_trimmed.is_empty() {
                let removed = genres.remove(pos);
                println!("Removed genre: {}", removed);
            } else {
                genres[pos] = new_trimmed.to_string();
                println!("Replaced '{}' with '{}'", prev_trimmed, new_trimmed);
            }
        }

        // Any other argument count
        _ => {
            eprintln!("Usage: genre <path>                 (list)");
            eprintln!("       genre <path> <new>               (add)");
            eprintln!("       genre <path> delete <name|index> (remove)");
            eprintln!("       genre <path> <prev> <new>        (replace)");
            return Err("Invalid arguments for genre command.".into());
        }
    }

    let tag_type = tagged_file.primary_tag_type();
    if tagged_file.tag(tag_type).is_none() {
        tagged_file.insert_tag(Tag::new(tag_type));
    }

    if let Some(tag) = tagged_file.tag_mut(tag_type) {
        write_genres(tag, &genres);
    }

    tagged_file.save_to_path(path, WriteOptions::default())?;
    Ok(())
}
