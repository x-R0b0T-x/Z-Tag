use std::collections::HashSet;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

pub const SUPPORTED_EXTENSIONS: &[&str] = &[
    "flac", "mp3", "wav", "aiff", "aif", "aifc", "m4a", "mp4", "m4b", "aac", "alac", "ogg", "oga",
    "opus", "spx", "ape", "wv", "mpc", "dsf", "tta", "mka", "wma", "asf", "webm",
];

pub fn is_supported_audio(path: &Path) -> bool {
    if !path.is_file() {
        return false;
    }
    path.extension()
        .and_then(|e| e.to_str())
        .map(|ext| {
            let lower = ext.to_ascii_lowercase();
            SUPPORTED_EXTENSIONS.contains(&lower.as_str())
        })
        .unwrap_or(false)
}

/// Expands files and folders into a deduplicated, naturally sorted list of supported audio files.
pub fn expand_input_paths(inputs: &[PathBuf]) -> Vec<PathBuf> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();

    for input in inputs {
        if input.is_dir() {
            for entry in WalkDir::new(input)
                .follow_links(false)
                .into_iter()
                .filter_map(|e| e.ok())
            {
                let p = entry.into_path();
                if is_supported_audio(&p) {
                    let key = canonical_key(&p);
                    if seen.insert(key) {
                        out.push(p);
                    }
                }
            }
        } else if is_supported_audio(input) {
            let key = canonical_key(input);
            if seen.insert(key) {
                out.push(input.clone());
            }
        }
    }

    out.sort_by(|a, b| nat_cmp(&a.to_string_lossy(), &b.to_string_lossy()));
    out
}

fn canonical_key(p: &Path) -> String {
    std::fs::canonicalize(p)
        .unwrap_or_else(|_| p.to_path_buf())
        .to_string_lossy()
        .to_ascii_lowercase()
}

/// Lightweight natural sort (so `track 2` comes before `track 10`).
fn nat_cmp(a: &str, b: &str) -> std::cmp::Ordering {
    let mut ai = a.chars().peekable();
    let mut bi = b.chars().peekable();

    loop {
        match (ai.peek(), bi.peek()) {
            (None, None) => return std::cmp::Ordering::Equal,
            (None, Some(_)) => return std::cmp::Ordering::Less,
            (Some(_), None) => return std::cmp::Ordering::Greater,
            (Some(&ac), Some(&bc)) if ac.is_ascii_digit() && bc.is_ascii_digit() => {
                let mut an = String::new();
                while let Some(&c) = ai.peek() {
                    if c.is_ascii_digit() {
                        an.push(c);
                        ai.next();
                    } else {
                        break;
                    }
                }
                let mut bn = String::new();
                while let Some(&c) = bi.peek() {
                    if c.is_ascii_digit() {
                        bn.push(c);
                        bi.next();
                    } else {
                        break;
                    }
                }
                let av = an.trim_start_matches('0');
                let bv = bn.trim_start_matches('0');
                let ord = av.len().cmp(&bv.len()).then_with(|| av.cmp(bv));
                if ord != std::cmp::Ordering::Equal {
                    return ord;
                }
            }
            (Some(&ac), Some(&bc)) => {
                let ord = ac.to_ascii_lowercase().cmp(&bc.to_ascii_lowercase());
                if ord != std::cmp::Ordering::Equal {
                    return ord;
                }
                ai.next();
                bi.next();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_audio_extensions_case_insensitively() {
        let dir = std::env::temp_dir().join("ztag_fmt_test");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let f_flac = dir.join("song.FLAC");
        let f_dsf = dir.join("track.dsf");
        let f_txt = dir.join("notes.txt");
        std::fs::write(&f_flac, b"x").unwrap();
        std::fs::write(&f_dsf, b"x").unwrap();
        std::fs::write(&f_txt, b"x").unwrap();

        assert!(is_supported_audio(&f_flac));
        assert!(is_supported_audio(&f_dsf));
        assert!(!is_supported_audio(&f_txt));

        let expanded = expand_input_paths(&[dir.clone()]);
        assert_eq!(expanded.len(), 2);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
