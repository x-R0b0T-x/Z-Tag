use crate::cover::{decode_base64_image, inspect_image_header, CoverInfo};
use crate::{Result, ZTagError};
use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;
use lofty::config::WriteOptions;
use lofty::file::{AudioFile, FileType, TaggedFileExt};
use lofty::picture::{MimeType, Picture, PictureType};
use lofty::tag::{ItemKey, ItemValue, Tag, TagExt, TagItem, TagType};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};

pub const DIFFERENT_SENTINEL: &str = "<different>";

/// Ordered standard fields shown first in the editor.
pub const STANDARD_FIELDS: &[&str] = &[
    "Artist",
    "Title",
    "Album",
    "Track",
    "Year",
    "Genre",
    "Disc",
    "Album Artist",
    "Composer",
    "BPM",
];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TagField {
    pub key: String,
    pub value: String,
    pub is_different: bool,
    pub is_standard: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioFileSummary {
    pub path: String,
    pub file_name: String,
    pub extension: String,
    pub artist: String,
    pub title: String,
    pub album: String,
    pub track: String,
    pub disc: String,
    pub duration_secs: u64,
    pub bitrate_kbps: u32,
    pub sample_rate_hz: u32,
    pub bit_depth: u8,
    pub channels: u8,
    pub tag_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionData {
    pub files: Vec<AudioFileSummary>,
    pub tags: Vec<TagField>,
    pub cover: Option<CoverInfo>,
    pub errors: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaveTagEdit {
    pub key: String,
    pub value: String,
    /// When true and value == "<different>", leave each file's existing value untouched.
    pub preserve_if_different: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "mode", rename_all = "snake_case")]
pub enum CoverAction {
    Keep,
    Remove,
    Replace {
        data_base64: String,
        mime: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavePayload {
    pub paths: Vec<String>,
    pub tags: Vec<SaveTagEdit>,
    pub removed_keys: Vec<String>,
    pub cover_action: CoverAction,
    /// Optional per-file Track / Disc overrides (e.g. from auto-number 01/02/03 or CD1/CD2 helper).
    #[serde(default)]
    pub per_file_tracks: BTreeMap<String, String>,
    #[serde(default)]
    pub per_file_discs: BTreeMap<String, String>,
    /// When true and cover is replaced, also save cover.png/cover.jpg once per album folder.
    #[serde(default)]
    pub save_cover_to_folder: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaveResult {
    pub saved_count: usize,
    pub errors: Vec<String>,
}

pub fn item_key_to_display(key: &ItemKey) -> String {
    match key {
        ItemKey::TrackArtist => "Artist".to_string(),
        ItemKey::TrackTitle => "Title".to_string(),
        ItemKey::AlbumTitle => "Album".to_string(),
        ItemKey::TrackNumber => "Track".to_string(),
        ItemKey::Year => "Year".to_string(),
        ItemKey::Genre => "Genre".to_string(),
        ItemKey::DiscNumber => "Disc".to_string(),
        ItemKey::AlbumArtist => "Album Artist".to_string(),
        ItemKey::Composer => "Composer".to_string(),
        ItemKey::Bpm | ItemKey::IntegerBpm => "BPM".to_string(),
        ItemKey::Comment => "comment".to_string(),
        ItemKey::CatalogNumber => "Catalog #".to_string(),
        ItemKey::Isrc => "isrc".to_string(),
        ItemKey::Label => "label".to_string(),
        ItemKey::EncodedBy => "encoded_by".to_string(),
        ItemKey::Publisher => "organization".to_string(),
        ItemKey::Barcode => "UPC".to_string(),
        ItemKey::InitialKey => "initial_key".to_string(),
        ItemKey::RecordingDate => "recording_date".to_string(),
        ItemKey::ReleaseDate => "release_time".to_string(),
        ItemKey::OriginalReleaseDate => "original_date".to_string(),
        ItemKey::OriginalArtist => "original_artist".to_string(),
        ItemKey::CopyrightMessage => "copyright".to_string(),
        ItemKey::EncoderSettings => "encoder_settings".to_string(),
        ItemKey::Lyricist => "lyricist".to_string(),
        ItemKey::Conductor => "conductor".to_string(),
        ItemKey::Remixer => "remixer".to_string(),
        ItemKey::Mood => "mood".to_string(),
        ItemKey::Language => "language".to_string(),
        ItemKey::TrackTotal => "track_total".to_string(),
        ItemKey::DiscTotal => "disc_total".to_string(),
        ItemKey::Unknown(raw) => normalize_unknown_label(raw),
        other => format!("{:?}", other),
    }
}

fn normalize_unknown_label(raw: &str) -> String {
    match raw.to_ascii_lowercase().as_str() {
        "tracknumber" => "Track".to_string(),
        "discnumber" => "Disc".to_string(),
        "albumartist" => "Album Artist".to_string(),
        "date" | "year" => "Year".to_string(),
        "bpm" | "tbpm" => "BPM".to_string(),
        "catalognumber" | "catalog" => "Catalog #".to_string(),
        _ => raw.to_string(),
    }
}

pub fn display_to_item_key(name: &str) -> ItemKey {
    match name.trim().to_ascii_lowercase().as_str() {
        "artist" => ItemKey::TrackArtist,
        "title" => ItemKey::TrackTitle,
        "album" => ItemKey::AlbumTitle,
        "track" | "tracknumber" => ItemKey::TrackNumber,
        "year" | "date" => ItemKey::Year,
        "genre" => ItemKey::Genre,
        "disc" | "discnumber" => ItemKey::DiscNumber,
        "album artist" | "albumartist" => ItemKey::AlbumArtist,
        "composer" => ItemKey::Composer,
        "bpm" | "tbpm" => ItemKey::Bpm,
        "comment" | "comments" => ItemKey::Comment,
        "catalog #" | "catalognumber" | "catalog" => ItemKey::CatalogNumber,
        "isrc" => ItemKey::Isrc,
        "label" => ItemKey::Label,
        "encoded_by" | "encodedby" => ItemKey::EncodedBy,
        "organization" | "publisher" => ItemKey::Publisher,
        "upc" | "barcode" => ItemKey::Barcode,
        "initial_key" | "initialkey" => ItemKey::InitialKey,
        "recording_date" => ItemKey::RecordingDate,
        "release_time" | "releasedate" => ItemKey::ReleaseDate,
        "original_date" => ItemKey::OriginalReleaseDate,
        "original_artist" => ItemKey::OriginalArtist,
        "copyright" => ItemKey::CopyrightMessage,
        "encoder_settings" => ItemKey::EncoderSettings,
        "lyricist" => ItemKey::Lyricist,
        "conductor" => ItemKey::Conductor,
        "remixer" => ItemKey::Remixer,
        "mood" => ItemKey::Mood,
        "language" => ItemKey::Language,
        "track_total" => ItemKey::TrackTotal,
        "disc_total" => ItemKey::DiscTotal,
        _ => ItemKey::Unknown(name.trim().to_string()),
    }
}

pub fn tag_type_label(tt: TagType) -> &'static str {
    match tt {
        TagType::Id3v2 => "ID3v2",
        TagType::Id3v1 => "ID3v1",
        TagType::VorbisComments => "Vorbis Comment",
        TagType::Mp4Ilst => "MP4 / iTunes",
        TagType::Ape => "APEv2",
        TagType::RiffInfo => "RIFF INFO",
        TagType::AiffText => "AIFF Text",
        _ => "Metadata",
    }
}

/// Deduplicates a list of multi-value strings while preserving original order (case-insensitive).
pub fn dedup_values(vals: Vec<String>) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut out = Vec::with_capacity(vals.len());
    for v in vals {
        let trimmed = v.trim();
        if trimmed.is_empty() {
            continue;
        }
        if seen.insert(trimmed.to_ascii_lowercase()) {
            out.push(trimmed.to_string());
        }
    }
    out
}

fn read_single_file_map(
    path: &Path,
) -> Result<(AudioFileSummary, BTreeMap<String, String>, Option<CoverInfo>)> {
    let tagged_file = lofty::read_from_path(path)?;
    let props = tagged_file.properties();
    let file_type = tagged_file.file_type();

    // Feature 3: On MP3 prefer ID3v2 over APEv2; on WAV prefer ID3v2 Unicode over RIFF INFO ANSI.
    let tag_opt = match file_type {
        FileType::Mpeg | FileType::Wav => tagged_file
            .tag(TagType::Id3v2)
            .or_else(|| tagged_file.primary_tag())
            .or_else(|| tagged_file.first_tag()),
        _ => tagged_file.primary_tag().or_else(|| tagged_file.first_tag()),
    };

    let mut grouped: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut cover: Option<CoverInfo> = None;
    let mut tt_label = tag_type_label(file_type.primary_tag_type()).to_string();

    if let Some(tag) = tag_opt {
        let tag_type = tag.tag_type();
        tt_label = tag_type_label(tag_type).to_string();

        let has_explicit_year = tag.items().any(|it| *it.key() == ItemKey::Year);

        for item in tag.items() {
            // Hide codec vendor header on VorbisComments (FLAC/OGG/Opus).
            if tag_type == TagType::VorbisComments && *item.key() == ItemKey::EncoderSoftware {
                continue;
            }

            let text = match item.value() {
                ItemValue::Text(s) => s.trim().to_string(),
                ItemValue::Locator(s) => s.trim().to_string(),
                ItemValue::Binary(_) => continue,
            };
            if text.is_empty() {
                continue;
            }

            let key_label = if *item.key() == ItemKey::RecordingDate
                && !has_explicit_year
                && (matches!(tag_type, TagType::Id3v2 | TagType::Mp4Ilst | TagType::VorbisComments)
                    || (text.len() == 4 && text.chars().all(|c| c.is_ascii_digit())))
            {
                "Year".to_string()
            } else {
                item_key_to_display(item.key())
            };

            grouped.entry(key_label).or_default().push(text);
        }

        let pics = tag.pictures();
        let chosen_pic = pics
            .iter()
            .find(|p| p.pic_type() == PictureType::CoverFront)
            .or_else(|| pics.first());

        if let Some(pic) = chosen_pic {
            let data = pic.data();
            let (w, h, mime_detected, fmt_label) = inspect_image_header(data).unwrap_or((
                0,
                0,
                pic.mime_type().map(|m| m.as_str()).unwrap_or("image/jpeg"),
                match pic.mime_type() {
                    Some(MimeType::Png) => "PNG",
                    Some(MimeType::Jpeg) => "JPEG",
                    Some(MimeType::Gif) => "GIF",
                    Some(MimeType::Bmp) => "BMP",
                    Some(MimeType::Unknown(ref m)) if m.eq_ignore_ascii_case("image/webp") => "WEBP",
                    _ => "IMAGE",
                },
            ));
            let pic_type_label = match pic.pic_type() {
                PictureType::CoverFront => "Front Album Cover",
                PictureType::CoverBack => "Back Album Cover",
                PictureType::Media => "Disc / Media",
                PictureType::Artist => "Artist",
                _ => "Cover Art",
            }
            .to_string();

            cover = Some(CoverInfo {
                width: w,
                height: h,
                size_bytes: data.len(),
                mime: mime_detected.to_string(),
                format_label: fmt_label.to_string(),
                pic_type_label,
                data_base64: BASE64.encode(data),
            });
        }
    }

    // Feature 5: deduplicate repeated multi-values automatically (e.g. "2026; 2026" -> "2026").
    let mut flat: BTreeMap<String, String> = BTreeMap::new();
    for (k, vals) in grouped {
        let deduped = dedup_values(vals);
        if !deduped.is_empty() {
            flat.insert(k, deduped.join("; "));
        }
    }

    let file_name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    let extension = path
        .extension()
        .map(|e| e.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();

    let summary = AudioFileSummary {
        path: path.to_string_lossy().to_string(),
        file_name,
        extension,
        artist: flat.get("Artist").cloned().unwrap_or_default(),
        title: flat.get("Title").cloned().unwrap_or_default(),
        album: flat.get("Album").cloned().unwrap_or_default(),
        track: flat.get("Track").cloned().unwrap_or_default(),
        disc: flat.get("Disc").cloned().unwrap_or_default(),
        duration_secs: props.duration().as_secs(),
        bitrate_kbps: props.audio_bitrate().unwrap_or(0),
        sample_rate_hz: props.sample_rate().unwrap_or(0),
        bit_depth: props.bit_depth().unwrap_or(0),
        channels: props.channels().unwrap_or(0),
        tag_type: tt_label,
    };

    Ok((summary, flat, cover))
}

pub fn load_session(paths: &[PathBuf]) -> SessionData {
    let mut files = Vec::new();
    let mut maps: Vec<BTreeMap<String, String>> = Vec::new();
    let mut first_cover: Option<CoverInfo> = None;
    let mut errors = Vec::new();

    for p in paths {
        match read_single_file_map(p) {
            Ok((summary, map, cov)) => {
                if first_cover.is_none() && cov.is_some() {
                    first_cover = cov;
                }
                files.push(summary);
                maps.push(map);
            }
            Err(e) => {
                errors.push(format!("{}: {}", p.display(), e));
            }
        }
    }

    let mut seen_lower = HashSet::new();
    let mut all_keys: Vec<(String, bool)> = Vec::new();
    for &std_key in STANDARD_FIELDS {
        seen_lower.insert(std_key.to_ascii_lowercase());
        all_keys.push((std_key.to_string(), true));
    }

    let mut extra_keys: BTreeMap<String, String> = BTreeMap::new();
    for m in &maps {
        for k in m.keys() {
            let lower = k.to_ascii_lowercase();
            if !seen_lower.contains(&lower) {
                extra_keys.entry(lower).or_insert_with(|| k.clone());
            }
        }
    }
    for (_, orig) in extra_keys {
        all_keys.push((orig, false));
    }

    let mut tags = Vec::new();
    for (key, is_standard) in all_keys {
        if maps.is_empty() {
            tags.push(TagField {
                key,
                value: String::new(),
                is_different: false,
                is_standard,
            });
            continue;
        }

        let vals: Vec<&str> = maps
            .iter()
            .map(|m| m.get(&key).map(|s| s.as_str()).unwrap_or(""))
            .collect();

        let first = vals[0];
        let all_same = vals.iter().all(|&v| v == first);
        if all_same {
            tags.push(TagField {
                key,
                value: first.to_string(),
                is_different: false,
                is_standard,
            });
        } else {
            tags.push(TagField {
                key,
                value: DIFFERENT_SENTINEL.to_string(),
                is_different: true,
                is_standard,
            });
        }
    }

    SessionData {
        files,
        tags,
        cover: first_cover,
        errors,
    }
}

fn mime_from_str(mime: &str) -> MimeType {
    match mime.to_ascii_lowercase().as_str() {
        "image/png" => MimeType::Png,
        "image/jpeg" | "image/jpg" => MimeType::Jpeg,
        "image/webp" => MimeType::Unknown("image/webp".to_string()),
        "image/gif" => MimeType::Gif,
        "image/bmp" => MimeType::Bmp,
        _ => MimeType::Png,
    }
}

fn insert_item_safe(tag: &mut Tag, item: TagItem) {
    if !tag.insert(item.clone()) {
        tag.insert_unchecked(item);
    }
}

fn push_item_safe(tag: &mut Tag, item: TagItem) {
    if !tag.push(item.clone()) {
        tag.push_unchecked(item);
    }
}

fn apply_tag_value(tag: &mut Tag, key_name: &str, value: &str) {
    let target_lower = key_name.trim().to_ascii_lowercase();
    let tag_type = tag.tag_type();

    let key = if target_lower == "year" || target_lower == "date" {
        match tag_type {
            TagType::VorbisComments | TagType::Id3v2 | TagType::Mp4Ilst => ItemKey::RecordingDate,
            _ => ItemKey::Year,
        }
    } else {
        display_to_item_key(key_name)
    };

    remove_matching_keys(tag, key_name);

    let trimmed = value.trim();
    if trimmed.is_empty() {
        return;
    }

    let is_mp4 = tag_type == TagType::Mp4Ilst;

    if is_mp4 && (key == ItemKey::TrackNumber || key == ItemKey::DiscNumber) {
        let digits: String = trimmed.chars().filter(|c| c.is_ascii_digit()).collect();
        if !digits.is_empty() {
            if let Ok(n) = digits.parse::<u32>() {
                insert_item_safe(tag, TagItem::new(key, ItemValue::Text(n.to_string())));
                return;
            }
        }
    }

    let supports_multi = matches!(
        tag_type,
        TagType::VorbisComments | TagType::Ape | TagType::Id3v2
    );
    if supports_multi && trimmed.contains("; ") {
        let parts = dedup_values(trimmed.split("; ").map(|s| s.to_string()).collect());
        for p in parts {
            push_item_safe(tag, TagItem::new(key.clone(), ItemValue::Text(p)));
        }
    } else {
        insert_item_safe(tag, TagItem::new(key, ItemValue::Text(trimmed.to_string())));
    }
}

fn remove_matching_keys(tag: &mut Tag, key_name: &str) {
    let target_lower = key_name.trim().to_ascii_lowercase();
    let mapped_key = display_to_item_key(key_name);

    let keys_to_remove: Vec<ItemKey> = tag
        .items()
        .map(|it| it.key().clone())
        .filter(|k| {
            *k == mapped_key
                || item_key_to_display(k).to_ascii_lowercase() == target_lower
                || matches!(k, ItemKey::Unknown(raw) if raw.to_ascii_lowercase() == target_lower)
                || ((target_lower == "year" || target_lower == "date")
                    && matches!(k, ItemKey::Year | ItemKey::RecordingDate))
                || (target_lower == "bpm" && matches!(k, ItemKey::Bpm | ItemKey::IntegerBpm))
        })
        .collect();

    for k in keys_to_remove {
        tag.remove_key(&k);
    }
}

pub fn save_session(payload: &SavePayload) -> SaveResult {
    let mut saved_count = 0usize;
    let mut errors = Vec::new();

    let replacement_cover_bytes: Option<(Vec<u8>, MimeType)> = match &payload.cover_action {
        CoverAction::Replace { data_base64, mime } => match decode_base64_image(data_base64) {
            Ok(bytes) => Some((bytes, mime_from_str(mime))),
            Err(e) => {
                return SaveResult {
                    saved_count: 0,
                    errors: vec![format!("Invalid cover image data: {}", e)],
                };
            }
        },
        _ => None,
    };

    for path_str in &payload.paths {
        let path = Path::new(path_str);
        match save_single_file(path, path_str, payload, replacement_cover_bytes.as_ref()) {
            Ok(()) => saved_count += 1,
            Err(e) => errors.push(format!("{}: {}", path_str, e)),
        }
    }

    // Feature 4: optionally write cover.png (or cover.jpg) once per unique album folder.
    if payload.save_cover_to_folder {
        if let Some((bytes, mime)) = replacement_cover_bytes.as_ref() {
            let file_name = match mime {
                MimeType::Jpeg => "cover.jpg",
                _ => "cover.png",
            };
            let mut written_dirs = HashSet::new();
            for path_str in &payload.paths {
                if let Some(parent) = Path::new(path_str).parent() {
                    let key = parent.to_string_lossy().to_ascii_lowercase();
                    if written_dirs.insert(key) {
                        let dest = parent.join(file_name);
                        if let Err(e) = std::fs::write(&dest, bytes) {
                            errors.push(format!("{}: {}", dest.display(), e));
                        }
                    }
                }
            }
        }
    }

    SaveResult { saved_count, errors }
}

fn save_single_file(
    path: &Path,
    path_key: &str,
    payload: &SavePayload,
    replacement_cover: Option<&(Vec<u8>, MimeType)>,
) -> Result<()> {
    let mut tagged_file = lofty::read_from_path(path)?;
    let file_type = tagged_file.file_type();
    let had_id3v2 = tagged_file.tag(TagType::Id3v2).is_some();
    let had_id3v1 = tagged_file.tag(TagType::Id3v1).is_some();
    let had_riff = tagged_file.tag(TagType::RiffInfo).is_some();
    let had_ape = tagged_file.tag(TagType::Ape).is_some();

    // Feature 3: WAV defaults to Unicode ID3v2 (supports French accents + embedded cover art).
    // MP3 defaults to ID3v2 (takes preference over APEv2).
    let primary_type = match file_type {
        FileType::Wav | FileType::Mpeg => TagType::Id3v2,
        _ => file_type.primary_tag_type(),
    };

    if tagged_file.tag(primary_type).is_none() {
        let mut new_tag = Tag::new(primary_type);
        if let Some(existing) = tagged_file.first_tag() {
            for item in existing.items() {
                insert_item_safe(&mut new_tag, item.clone());
            }
            for pic in existing.pictures() {
                new_tag.push_picture(pic.clone());
            }
        }
        tagged_file.insert_tag(new_tag);
    }

    // Remove deleted keys from APEv2 on MP3 (without touching ReplayGain/unrelated APE tags).
    if file_type == FileType::Mpeg && had_ape && !payload.removed_keys.is_empty() {
        if let Some(ape_tag) = tagged_file.tag_mut(TagType::Ape) {
            for key_name in &payload.removed_keys {
                remove_matching_keys(ape_tag, key_name);
            }
            let _ = ape_tag.save_to_path(path, WriteOptions::default());
        }
    }

    let tag = tagged_file
        .tag_mut(primary_type)
        .ok_or_else(|| ZTagError::Other("Unable to create writable tag for this file".to_string()))?;

    for key_name in &payload.removed_keys {
        remove_matching_keys(tag, key_name);
    }

    for edit in &payload.tags {
        if edit.preserve_if_different && edit.value == DIFFERENT_SENTINEL {
            continue;
        }
        apply_tag_value(tag, &edit.key, &edit.value);
    }

    if let Some(track) = payload.per_file_tracks.get(path_key) {
        apply_tag_value(tag, "Track", track);
    }
    if let Some(disc) = payload.per_file_discs.get(path_key) {
        apply_tag_value(tag, "Disc", disc);
    }

    match payload.cover_action {
        CoverAction::Keep => {}
        CoverAction::Remove => {
            while !tag.pictures().is_empty() {
                tag.remove_picture(0);
            }
        }
        CoverAction::Replace { .. } => {
            if let Some((bytes, mime)) = replacement_cover {
                tag.remove_picture_type(PictureType::CoverFront);
                if tag.pictures().len() == 1 && tag.pictures()[0].pic_type() == PictureType::Other {
                    tag.remove_picture(0);
                }
                let pic = Picture::new_unchecked(
                    PictureType::CoverFront,
                    Some(mime.clone()),
                    None,
                    bytes.clone(),
                );
                tag.push_picture(pic);
            }
        }
    }

    if tag.is_empty() {
        let _ = primary_type.remove_from_path(path);
    } else {
        tag.save_to_path(path, WriteOptions::default())?;
    }

    // Remove stale secondary tags that could resurrect deleted values on reopen.
    if file_type == FileType::Flac && had_id3v2 {
        let _ = TagType::Id3v2.remove_from_path(path);
    }
    if file_type == FileType::Mpeg && had_id3v1 {
        let _ = TagType::Id3v1.remove_from_path(path);
    }
    if file_type == FileType::Wav && had_riff {
        let _ = TagType::RiffInfo.remove_from_path(path);
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{DynamicImage, ImageBuffer, ImageFormat, Rgb};
    use std::io::{Cursor, Write};

    fn create_test_wav(path: &Path) {
        let num_samples: u32 = 441;
        let data_size = num_samples * 2;
        let file_size = 36 + data_size;
        let mut f = std::fs::File::create(path).unwrap();
        f.write_all(b"RIFF").unwrap();
        f.write_all(&file_size.to_le_bytes()).unwrap();
        f.write_all(b"WAVE").unwrap();
        f.write_all(b"fmt ").unwrap();
        f.write_all(&16u32.to_le_bytes()).unwrap();
        f.write_all(&1u16.to_le_bytes()).unwrap();
        f.write_all(&1u16.to_le_bytes()).unwrap();
        f.write_all(&44100u32.to_le_bytes()).unwrap();
        f.write_all(&88200u32.to_le_bytes()).unwrap();
        f.write_all(&2u16.to_le_bytes()).unwrap();
        f.write_all(&16u16.to_le_bytes()).unwrap();
        f.write_all(b"data").unwrap();
        f.write_all(&data_size.to_le_bytes()).unwrap();
        f.write_all(&vec![0u8; data_size as usize]).unwrap();
    }

    fn create_test_flac(path: &Path, vendor: &str, comments: &[(&str, &str)]) {
        let mut out = Vec::new();
        out.extend_from_slice(b"fLaC");
        out.push(0x00);
        out.extend_from_slice(&34u32.to_be_bytes()[1..]);
        let mut si = [0u8; 34];
        si[0..2].copy_from_slice(&4096u16.to_be_bytes());
        si[2..4].copy_from_slice(&4096u16.to_be_bytes());
        let packed = (44100u64 << 44) | (1u64 << 41) | (15u64 << 36) | 441u64;
        si[10..18].copy_from_slice(&packed.to_be_bytes());
        out.extend_from_slice(&si);

        let mut vc = Vec::new();
        vc.extend_from_slice(&(vendor.len() as u32).to_le_bytes());
        vc.extend_from_slice(vendor.as_bytes());
        vc.extend_from_slice(&(comments.len() as u32).to_le_bytes());
        for (k, v) in comments {
            let entry = format!("{}={}", k, v);
            vc.extend_from_slice(&(entry.len() as u32).to_le_bytes());
            vc.extend_from_slice(entry.as_bytes());
        }
        out.push(0x84);
        out.extend_from_slice(&(vc.len() as u32).to_be_bytes()[1..]);
        out.extend_from_slice(&vc);
        out.extend_from_slice(&[0xFF, 0xF8, 0x69, 0x00, 0x00, 0x00, 0x00, 0x00]);
        std::fs::write(path, out).unwrap();
    }

    #[test]
    fn deduplicates_repeated_multi_values() {
        let out = dedup_values(vec!["2026".into(), "2026".into(), "2025".into()]);
        assert_eq!(out, vec!["2026", "2025"]);
    }

    #[test]
    fn wav_unicode_french_accents_and_cover_round_trip() {
        let dir = std::env::temp_dir().join("ztag_wav_unicode_test");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        let p = dir.join("cafe.wav");
        create_test_wav(&p);

        let img = ImageBuffer::from_fn(8, 8, |_, _| Rgb([96u8, 205u8, 255u8]));
        let mut png = Vec::new();
        DynamicImage::ImageRgb8(img)
            .write_to(&mut Cursor::new(&mut png), ImageFormat::Png)
            .unwrap();

        let res = save_session(&SavePayload {
            paths: vec![p.to_string_lossy().into()],
            tags: vec![
                SaveTagEdit { key: "Artist".into(), value: "Été à Paris".into(), preserve_if_different: false },
                SaveTagEdit { key: "Title".into(), value: "Café & Récréation".into(), preserve_if_different: false },
                SaveTagEdit { key: "Year".into(), value: "2026; 2026".into(), preserve_if_different: false },
            ],
            removed_keys: vec![],
            cover_action: CoverAction::Replace {
                data_base64: BASE64.encode(&png),
                mime: "image/png".into(),
            },
            per_file_tracks: BTreeMap::new(),
            per_file_discs: BTreeMap::new(),
            save_cover_to_folder: true,
        });
        assert_eq!(res.saved_count, 1, "errors: {:?}", res.errors);
        assert!(dir.join("cover.png").exists(), "cover.png should be saved in album folder");

        let reloaded = load_session(&[p.clone()]);
        assert_eq!(reloaded.files[0].tag_type, "ID3v2");
        assert_eq!(reloaded.tags.iter().find(|t| t.key == "Artist").unwrap().value, "Été à Paris");
        assert_eq!(reloaded.tags.iter().find(|t| t.key == "Title").unwrap().value, "Café & Récréation");
        assert_eq!(reloaded.tags.iter().find(|t| t.key == "Year").unwrap().value, "2026");
        assert!(reloaded.cover.is_some());

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn flac_round_trip_edit_delete_cover_and_clear() {
        let dir = std::env::temp_dir().join("ztag_flac_test");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        let p = dir.join("test.flac");
        create_test_flac(
            &p,
            "reference libFLAC 1.3.3 20190804",
            &[("ALBUM", "DJ Express"), ("GENRE", "Dance"), ("TITLE", "Track 1")],
        );

        let initial = load_session(&[p.clone()]);
        assert!(initial.errors.is_empty());
        assert_eq!(initial.tags.iter().find(|t| t.key == "Album").unwrap().value, "DJ Express");
        assert_eq!(initial.tags.iter().find(|t| t.key == "Genre").unwrap().value, "Dance");
        assert!(initial.tags.iter().all(|t| t.key != "EncoderSoftware"));

        let img = ImageBuffer::from_fn(10, 10, |_, _| Rgb([245u8, 158u8, 11u8]));
        let mut png = Vec::new();
        DynamicImage::ImageRgb8(img)
            .write_to(&mut Cursor::new(&mut png), ImageFormat::Png)
            .unwrap();

        let res = save_session(&SavePayload {
            paths: vec![p.to_string_lossy().into()],
            tags: vec![
                SaveTagEdit { key: "Artist".into(), value: "DJ Atomix".into(), preserve_if_different: false },
                SaveTagEdit { key: "Album".into(), value: "New Album".into(), preserve_if_different: false },
                SaveTagEdit { key: "Year".into(), value: "2026".into(), preserve_if_different: false },
                SaveTagEdit { key: "www".into(), value: "example.com".into(), preserve_if_different: false },
            ],
            removed_keys: vec!["Genre".into()],
            cover_action: CoverAction::Replace {
                data_base64: BASE64.encode(&png),
                mime: "image/png".into(),
            },
            per_file_tracks: BTreeMap::new(),
            per_file_discs: BTreeMap::new(),
            save_cover_to_folder: false,
        });
        assert_eq!(res.saved_count, 1, "save errors: {:?}", res.errors);

        let after = load_session(&[p.clone()]);
        assert_eq!(after.tags.iter().find(|t| t.key == "Artist").unwrap().value, "DJ Atomix");
        assert_eq!(after.tags.iter().find(|t| t.key == "Album").unwrap().value, "New Album");
        assert_eq!(after.tags.iter().find(|t| t.key == "Year").unwrap().value, "2026");
        assert_eq!(after.tags.iter().find(|t| t.key == "Genre").unwrap().value, "");
        assert_eq!(after.tags.iter().find(|t| t.key == "www").unwrap().value, "example.com");
        assert!(after.cover.is_some());

        let all_keys: Vec<String> = after.tags.iter().map(|t| t.key.clone()).collect();
        let res_clear = save_session(&SavePayload {
            paths: vec![p.to_string_lossy().into()],
            tags: vec![],
            removed_keys: all_keys,
            cover_action: CoverAction::Remove,
            per_file_tracks: BTreeMap::new(),
            per_file_discs: BTreeMap::new(),
            save_cover_to_folder: false,
        });
        assert_eq!(res_clear.saved_count, 1);

        let empty = load_session(&[p.clone()]);
        assert_eq!(empty.tags.iter().find(|t| t.key == "Artist").unwrap().value, "");
        assert!(empty.cover.is_none());

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn multi_file_save_merge_and_remove_works() {
        let dir = std::env::temp_dir().join("ztag_tags_test");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        let p1 = dir.join("a.wav");
        let p2 = dir.join("b.wav");
        create_test_wav(&p1);
        create_test_wav(&p2);

        let res = save_session(&SavePayload {
            paths: vec![p1.to_string_lossy().into(), p2.to_string_lossy().into()],
            tags: vec![
                SaveTagEdit { key: "Artist".into(), value: "DJ Atomix".into(), preserve_if_different: false },
                SaveTagEdit { key: "Album".into(), value: "Only In My Dreams".into(), preserve_if_different: false },
                SaveTagEdit { key: "comment".into(), value: "spam-url.example".into(), preserve_if_different: false },
            ],
            removed_keys: vec![],
            cover_action: CoverAction::Keep,
            per_file_tracks: BTreeMap::new(),
            per_file_discs: BTreeMap::new(),
            save_cover_to_folder: false,
        });
        assert_eq!(res.saved_count, 2, "errors: {:?}", res.errors);

        let mut tracks = BTreeMap::new();
        tracks.insert(p1.to_string_lossy().to_string(), "01".to_string());
        tracks.insert(p2.to_string_lossy().to_string(), "02".to_string());
        let res2 = save_session(&SavePayload {
            paths: vec![p1.to_string_lossy().into(), p2.to_string_lossy().into()],
            tags: vec![],
            removed_keys: vec!["comment".into()],
            cover_action: CoverAction::Keep,
            per_file_tracks: tracks,
            per_file_discs: BTreeMap::new(),
            save_cover_to_folder: false,
        });
        assert_eq!(res2.saved_count, 2);

        let session = load_session(&[p1.clone(), p2.clone()]);
        assert_eq!(session.tags.iter().find(|t| t.key == "Artist").unwrap().value, "DJ Atomix");
        assert!(session.tags.iter().find(|t| t.key == "Track").unwrap().is_different);
        assert!(session.tags.iter().all(|t| t.key.to_ascii_lowercase() != "comment"));

        let _ = std::fs::remove_dir_all(&dir);
    }
}
