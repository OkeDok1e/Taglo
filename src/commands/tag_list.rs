use lofty::config::WriteOptions;
use lofty::file::TaggedFileExt;
use lofty::prelude::*;
use lofty::read_from_path;
use lofty::tag::{ItemKey, ItemValue, Tag, TagItem};
use std::error::Error;
use std::path::Path;

fn read_items(tag: &Tag, key: ItemKey) -> Vec<String> {
    tag.get_strings(key)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned)
        .collect()
}

fn write_items(tag: &mut Tag, key: ItemKey, items: &[String], max_items: Option<usize>) {
    tag.remove_key(key);

    let iter: Box<dyn Iterator<Item = &String>> = match max_items {
        Some(limit) => Box::new(items.iter().take(limit)),
        None => Box::new(items.iter()),
    };

    for item in iter {
        tag.push(TagItem::new(key.clone(), ItemValue::Text(item.clone())));
    }
}

pub fn run_multi_value(
    cmd_name: &str,
    singular: &str,
    plural: &str,
    key: ItemKey,
    max_items: Option<usize>,
    file_path: &str,
    args: Vec<String>,
) -> Result<(), Box<dyn Error>> {
    let path = Path::new(file_path);
    let mut tagged_file = read_from_path(path)?;

    let mut items = tagged_file
        .primary_tag()
        .or_else(|| tagged_file.first_tag())
        .map(|tag| read_items(tag, key.clone()))
        .unwrap_or_default();

    println!("File: {}", path.display());

    let arg_refs: Vec<&str> = args.iter().map(String::as_str).collect();

    match arg_refs.as_slice() {
        [] => {
            if items.is_empty() {
                println!("{plural}: <none>");
            } else {
                println!("{plural}:");
                for (i, item) in items.iter().enumerate() {
                    println!("  {}. {}", i + 1, item);
                }
            }
            return Ok(());
        }

        [new_item] => {
            let trimmed = new_item.trim();
            if trimmed.is_empty() {
                return Err(format!("New {singular} cannot be empty.").into());
            }
            if let Some(limit) = max_items
                && items.len() >= limit
            {
                return Err(format!("Cannot add {singular}: already at max of {limit}.").into());
            }
            if items.iter().any(|existing| existing.eq_ignore_ascii_case(trimmed)) {
                println!("{singular} already exists: {trimmed}");
                return Ok(());
            }

            items.push(trimmed.to_string());
            println!("Added {singular}: {trimmed}");
        }

        ["delete" | "remove", target] => {
            let trimmed = target.trim();
            if trimmed.is_empty() {
                return Err(format!("Specify a {singular} name or 1-based index to delete.").into());
            }

            if let Ok(index) = trimmed.parse::<usize>() {
                if index == 0 || index > items.len() {
                    return Err(format!("{singular} index out of range: {index}").into());
                }
                let removed = items.remove(index - 1);
                println!("Removed {singular}: {removed}");
            } else {
                let pos = items
                    .iter()
                    .position(|existing| existing.eq_ignore_ascii_case(trimmed))
                    .ok_or_else(|| format!("{singular} not found: {trimmed}"))?;
                let removed = items.remove(pos);
                println!("Removed {singular}: {removed}");
            }
        }

        [prev_item, new_item] => {
            let prev_trimmed = prev_item.trim();
            let new_trimmed = new_item.trim();

            let pos = items
                .iter()
                .position(|existing| existing.eq_ignore_ascii_case(prev_trimmed))
                .ok_or_else(|| format!("{singular} not found: {prev_trimmed}"))?;

            if new_trimmed.is_empty() {
                let removed = items.remove(pos);
                println!("Removed {singular}: {removed}");
            } else {
                items[pos] = new_trimmed.to_string();
                println!("Replaced '{prev_trimmed}' with '{new_trimmed}'");
            }
        }

        _ => {
            eprintln!("Usage: {cmd_name} <path>                 (list)");
            eprintln!("       {cmd_name} <path> <new>               (add)");
            eprintln!("       {cmd_name} <path> delete <name|index> (remove)");
            eprintln!("       {cmd_name} <path> <prev> <new>        (replace)");
            return Err(format!("Invalid arguments for {cmd_name} command.").into());
        }
    }

    let tag_type = tagged_file.primary_tag_type();
    if tagged_file.tag(tag_type).is_none() {
        tagged_file.insert_tag(Tag::new(tag_type));
    }

    if let Some(tag) = tagged_file.tag_mut(tag_type) {
        write_items(tag, key, &items, max_items);
    }

    tagged_file.save_to_path(path, WriteOptions::default())?;
    Ok(())
}
