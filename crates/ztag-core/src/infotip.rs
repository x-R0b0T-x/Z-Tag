use crate::cover::{format_bytes_human, inspect_image_header};
use crate::formats::is_supported_audio;
use crate::tags::tag_type_label;
use lofty::file::{AudioFile, TaggedFileExt};
use lofty::picture::PictureType;
use lofty::tag::Accessor;
use std::path::Path;

/// Builds a concise multi-line tooltip string for Windows Explorer hover (IQueryInfo).
pub fn format_explorer_infotip(path: &Path) -> Option<String> {
    if !is_supported_audio(path) {
        return None;
    }

    let tagged_file = lofty::read_from_path(path).ok()?;
    let props = tagged_file.properties();
    let tag_opt = tagged_file.primary_tag().or_else(|| tagged_file.first_tag());

    let mut lines = Vec::with_capacity(5);

    if let Some(tag) = tag_opt {
        let artist = tag.artist().map(|s| s.to_string()).unwrap_or_default();
        let title = tag.title().map(|s| s.to_string()).unwrap_or_default();
        let album = tag.album().map(|s| s.to_string()).unwrap_or_default();
        let year = tag.year().map(|y| y.to_string()).unwrap_or_default();
        let genre = tag.genre().map(|s| s.to_string()).unwrap_or_default();
        let track = tag.track().map(|t| format!("{:02}", t)).unwrap_or_default();
        let disc = tag.disk().map(|d| d.to_string()).unwrap_or_default();

        if !artist.is_empty() && !title.is_empty() {
            lines.push(format!("{} — {}", artist, title));
        } else if !title.is_empty() {
            lines.push(title);
        }

        let mut line2_parts = Vec::new();
        if !album.is_empty() {
            if !year.is_empty() {
                line2_parts.push(format!("{} ({})", album, year));
            } else {
                line2_parts.push(album);
            }
        } else if !year.is_empty() {
            line2_parts.push(year);
        }
        if !track.is_empty() {
            line2_parts.push(format!("Track {}", track));
        }
        if !disc.is_empty() {
            line2_parts.push(format!("Disc {}", disc));
        }
        if !line2_parts.is_empty() {
            lines.push(line2_parts.join(" · "));
        }

        if !genre.is_empty() {
            lines.push(format!("Genre: {}", genre));
        }
    }

    let ext = path
        .extension()
        .map(|e| e.to_string_lossy().to_ascii_uppercase())
        .unwrap_or_else(|| "AUDIO".to_string());
    let mut tech = vec![ext];
    if let Some(br) = props.audio_bitrate() {
        if br > 0 {
            tech.push(format!("{} kbps", br));
        }
    }
    if let Some(sr) = props.sample_rate() {
        if sr > 0 {
            tech.push(format!("{:.1} kHz", sr as f64 / 1000.0));
        }
    }
    if let Some(bd) = props.bit_depth() {
        if bd > 0 {
            tech.push(format!("{}-bit", bd));
        }
    }
    let dur = props.duration().as_secs();
    tech.push(format!("{:02}:{:02}", dur / 60, dur % 60));
    lines.push(tech.join(" · "));

    let mut meta_line = Vec::new();
    let tt = tag_opt
        .map(|t| tag_type_label(t.tag_type()))
        .unwrap_or_else(|| tag_type_label(tagged_file.file_type().primary_tag_type()));
    meta_line.push(format!("Tags: {}", tt));

    if let Some(tag) = tag_opt {
        let pics = tag.pictures();
        if let Some(pic) = pics
            .iter()
            .find(|p| p.pic_type() == PictureType::CoverFront)
            .or_else(|| pics.first())
        {
            let data = pic.data();
            let size_str = format_bytes_human(data.len());
            if let Some((w, h, _, label)) = inspect_image_header(data) {
                meta_line.push(format!("Cover: {}×{} {} ({})", w, h, label, size_str));
            } else {
                meta_line.push(format!("Cover: {}", size_str));
            }
        }
    }
    lines.push(meta_line.join(" · "));

    Some(lines.join("\n"))
}
