use cowcow_core::Modality;
use std::path::Path;

pub fn detect_modality(path: &Path) -> Modality {
    match path
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase()
        .as_str()
    {
        "wav" | "flac" | "mp3" | "m4a" | "ogg" => Modality::Audio,
        "jpg" | "jpeg" | "png" | "webp" | "bmp" | "tif" | "tiff" => Modality::Image,
        "mp4" | "mov" | "mkv" | "avi" | "webm" => Modality::Video,
        _ => Modality::Binary,
    }
}
