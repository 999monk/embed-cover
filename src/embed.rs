use anyhow::{Context, Result};
use lofty::config::WriteOptions;
use lofty::picture::{MimeType, Picture, PictureType};
use lofty::prelude::*;
use lofty::probe::Probe;
use lofty::tag::Tag;
use std::fs;
use std::path::Path;

pub fn has_cover(path: &Path) -> Result<bool> {
    let tagged_file = Probe::open(path)
        .with_context(|| format!("Failed to open: {}", path.display()))?
        .read()
        .with_context(|| format!("Failed to read metadata: {}", path.display()))?;

    let tag = tagged_file
        .primary_tag()
        .or_else(|| tagged_file.first_tag());

    let has_pic = tag
        .map(|t| {
            t.pictures()
                .iter()
                .any(|p| p.pic_type() == PictureType::CoverFront)
        })
        .unwrap_or(false);

    Ok(has_pic)
}

pub fn embed_cover(audio_path: &Path, image_path: &Path) -> Result<()> {
    // Read image
    let image_data = fs::read(image_path)
        .with_context(|| format!("Failed to read image: {}", image_path.display()))?;

    // Detect MIME type
    let mime_type = detect_mime_type(image_path)?;

    // Create picture - mime_type must be Option<MimeType>
    let picture =
        Picture::new_unchecked(PictureType::CoverFront, Some(mime_type), None, image_data);

    // Read audio file
    let tagged_file = Probe::open(audio_path)
        .with_context(|| format!("Failed to open audio: {}", audio_path.display()))?
        .read()
        .with_context(|| format!("Failed to parse audio: {}", audio_path.display()))?;

    // Get or create tag (immutable read)
    let tag = tagged_file
        .primary_tag()
        .or_else(|| tagged_file.first_tag());

    let mut new_tag = match tag {
        Some(t) => t.clone(),
        None => Tag::new(tagged_file.file_type().primary_tag_type()),
    };

    // Remove existing cover if any
    new_tag.remove_picture_type(PictureType::CoverFront);

    // Add new cover
    new_tag.push_picture(picture);

    // Save
    let write_options = WriteOptions::default();
    new_tag
        .save_to_path(audio_path, write_options)
        .with_context(|| format!("Failed to save: {}", audio_path.display()))?;

    Ok(())
}

fn detect_mime_type(path: &Path) -> Result<MimeType> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();

    match ext.as_str() {
        "jpg" | "jpeg" => Ok(MimeType::Jpeg),
        "png" => Ok(MimeType::Png),
        _ => anyhow::bail!("Unsupported image format: {}", ext),
    }
}

pub fn supported_audio_format(path: &Path) -> bool {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();

    matches!(
        ext.as_str(),
        "mp3" | "flac" | "m4a" | "mp4" | "ogg" | "opus" | "wma"
    )
}
