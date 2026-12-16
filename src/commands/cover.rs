use lofty::config::WriteOptions;
use lofty::file::TaggedFileExt;
use lofty::picture::{Picture, PictureType};
use lofty::probe::Probe;
use lofty::tag::TagExt;
use std::error::Error;
use std::fs::File;
use viuer::{Config, print};

pub fn run(file_path: &str, args: Vec<String>) -> Result<(), Box<dyn Error>> {
    match args.as_slice() {
        [] => preview_cover(file_path),
        [image_path] => set_cover(file_path, image_path),
        _ => Err("Usage: taglo cover <file_path> [image_path]".into()),
    }
}

fn preview_cover(file_path: &str) -> Result<(), Box<dyn Error>> {
    let tagged_file = Probe::open(file_path)?.read()?;
    let tag = tagged_file
        .primary_tag()
        .or_else(|| tagged_file.first_tag())
        .ok_or("No metadata tag found in file.")?;

    let picture = tag
        .pictures()
        .iter()
        .find(|p| p.pic_type() == PictureType::CoverFront)
        .or_else(|| tag.pictures().first())
        .ok_or("No cover image found in file.")?;

    let img = image::load_from_memory(picture.data())?;
    let conf = Config {
        absolute_offset: false,
        ..Default::default()
    };
    print(&img, &conf)?;
    Ok(())
}

fn set_cover(audio_path: &str, image_path: &str) -> Result<(), Box<dyn Error>> {
    let mut img_file = File::open(image_path)?;
    let mut picture = Picture::from_reader(&mut img_file)?;
    picture.set_pic_type(PictureType::CoverFront);

    let mut tagged_file = Probe::open(audio_path)?.read()?;
    let tag_type = tagged_file
        .primary_tag()
        .map(|t| t.tag_type())
        .or_else(|| tagged_file.first_tag().map(|t| t.tag_type()))
        .unwrap_or_else(|| tagged_file.file_type().primary_tag_type());

    if tagged_file.tag(tag_type).is_none() {
        tagged_file.insert_tag(lofty::tag::Tag::new(tag_type));
    }

    let tag = tagged_file
        .tag_mut(tag_type)
        .ok_or_else(|| format!("Could not create tag of type {tag_type:?}"))?;

    tag.remove_picture_type(PictureType::CoverFront);
    tag.push_picture(picture);
    tag.save_to_path(audio_path, WriteOptions::default())?;

    preview_cover(audio_path)?;
    Ok(())
}

