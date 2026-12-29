use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::Path;

pub const DEFAULT_RENAME_PATTERN: &str = "%artist% - %title%";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RenameInput {
    pub path: String,
    pub artist: String,
    pub title: String,
    pub album: String,
    pub track: String,
    pub disc: String,
    pub year: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RenamePreviewItem {
    pub old_path: String,
    pub old_name: String,
    pub new_path: String,
    pub new_name: String,
    pub changed: bool,
    pub conflict: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RenameOp {
    pub old_path: String,
    pub new_path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RenameResult {
    pub renamed_count: usize,
    pub errors: Vec<String>,
    pub updated_paths: Vec<(String, String)>,
}

/// Replaces characters forbidden in Windows filenames.
/// Preserves artist names like `AC/DC` -> `AC-DC` and `K/DA` -> `K-DA`.
pub fn sanitize_filename_part(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    let mut out = String::with_capacity(s.len());
    for (i, &ch) in chars.iter().enumerate() {
        match ch {
            '/' => {
                let prev_alnum = i > 0 && chars[i - 1].is_alphanumeric();
                let next_alnum = i + 1 < chars.len() && chars[i + 1].is_alphanumeric();
                if prev_alnum && next_alnum {
                    out.push('-');
                } else {
                    out.push('_');
                }
            }
            '<' | '>' | ':' | '"' | '\\' | '|' | '?' | '*' => out.push('_'),
            c if (c as u32) < 32 => {}
            c => out.push(c),
        }
    }
    out.trim().trim_end_matches('.').to_string()
}

pub fn format_track_padded(raw: &str, width: usize) -> String {
    let digits: String = raw
        .split('/')
        .next()
        .unwrap_or(raw)
        .chars()
        .filter(|c| c.is_ascii_digit())
        .collect();
    if digits.is_empty() {
        return String::new();
    }
    if let Ok(n) = digits.parse::<u32>() {
        format!("{:0width$}", n, width = width)
    } else {
        digits
    }
}

fn to_title_case(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut new_word = true;
    for ch in s.chars() {
        if ch.is_alphanumeric() {
            if new_word {
                for up in ch.to_uppercase() {
                    out.push(up);
                }
                new_word = false;
            } else {
                for lo in ch.to_lowercase() {
                    out.push(lo);
                }
            }
        } else {
            out.push(ch);
            new_word = !matches!(ch, '\'' | '’');
        }
    }
    out
}

fn fold_ascii(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        let mapped = match ch {
            'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' => 'a',
            'À' | 'Á' | 'Â' | 'Ã' | 'Ä' | 'Å' => 'A',
            'è' | 'é' | 'ê' | 'ë' => 'e',
            'È' | 'É' | 'Ê' | 'Ë' => 'E',
            'ì' | 'í' | 'î' | 'ï' => 'i',
            'Ì' | 'Í' | 'Î' | 'Ï' => 'I',
            'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ø' => 'o',
            'Ò' | 'Ó' | 'Ô' | 'Õ' | 'Ö' | 'Ø' => 'O',
            'ù' | 'ú' | 'û' | 'ü' => 'u',
            'Ù' | 'Ú' | 'Û' | 'Ü' => 'U',
            'ç' => 'c',
            'Ç' => 'C',
            'ñ' => 'n',
            'Ñ' => 'N',
            'ý' | 'ÿ' => 'y',
            'Ý' | 'Ÿ' => 'Y',
            'ß' => {
                out.push_str("ss");
                continue;
            }
            'œ' => {
                out.push_str("oe");
                continue;
            }
            'Œ' => {
                out.push_str("OE");
                continue;
            }
            'æ' => {
                out.push_str("ae");
                continue;
            }
            'Æ' => {
                out.push_str("AE");
                continue;
            }
            other => other,
        };
        out.push(mapped);
    }
    out
}

/// Evaluates dynamic filename rename modifiers:
/// `[TITLECASE]...[]`, `[ASCII]...[]`, `[STRIP]chars,text[]`, `[FIRSTVALUE]a,b[]`.
pub fn eval_rename_modifiers(input: &str) -> String {
    let mut s = input.to_string();
    for (tag, func) in [
        ("[TITLECASE]", 0u8),
        ("[ASCII]", 1u8),
        ("[STRIP]", 2u8),
        ("[FIRSTVALUE]", 3u8),
    ] {
        loop {
            let upper = s.to_ascii_uppercase();
            let Some(start) = upper.find(tag) else {
                break;
            };
            let body_start = start + tag.len();
            let Some(end_rel) = s[body_start..].find("[]") else {
                break;
            };
            let body = &s[body_start..body_start + end_rel];
            let replacement = match func {
                0 => to_title_case(body),
                1 => fold_ascii(body),
                2 => {
                    if let Some((chars, text)) = body.split_once(',') {
                        text.chars().filter(|c| !chars.contains(*c)).collect()
                    } else {
                        body.to_string()
                    }
                }
                3 => body
                    .split(',')
                    .map(|p| p.trim())
                    .find(|p| !p.is_empty())
                    .unwrap_or("")
                    .to_string(),
                _ => body.to_string(),
            };
            s.replace_range(start..body_start + end_rel + 2, &replacement);
        }
    }
    s
}

pub fn preview_rename(files: &[RenameInput], pattern: &str) -> Vec<RenamePreviewItem> {
    let pat = if pattern.trim().is_empty() {
        DEFAULT_RENAME_PATTERN
    } else {
        pattern.trim()
    };

    let mut target_counts: HashSet<String> = HashSet::new();
    let mut items = Vec::with_capacity(files.len());

    for f in files {
        let old_p = Path::new(&f.path);
        let parent = old_p.parent().unwrap_or_else(|| Path::new("."));
        let old_name = old_p
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        let ext = old_p
            .extension()
            .map(|e| format!(".{}", e.to_string_lossy()))
            .unwrap_or_default();

        let track_pad = format_track_padded(&f.track, 2);
        let expanded = pat
            .replace("%artist%", &f.artist)
            .replace("%title%", &f.title)
            .replace("%album%", &f.album)
            .replace("%track%", &f.track)
            .replace("%track02%", &track_pad)
            .replace("%disc%", &f.disc)
            .replace("%year%", &f.year);

        let modified = eval_rename_modifiers(&expanded);
        let stem = sanitize_filename_part(&modified);
        let new_name = if stem.is_empty() {
            old_name.clone()
        } else {
            format!("{}{}", stem, ext)
        };
        let new_p = parent.join(&new_name);
        let new_path = new_p.to_string_lossy().to_string();
        let changed = old_name != new_name;

        let lower_new = new_path.to_ascii_lowercase();
        let lower_old = f.path.to_ascii_lowercase();
        let mut conflict = None;
        if stem.is_empty() {
            conflict = Some("Empty filename from tags".to_string());
        } else if changed && !target_counts.insert(lower_new.clone()) {
            conflict = Some("Duplicate target name in batch".to_string());
        } else if changed && lower_new != lower_old && new_p.exists() {
            conflict = Some("File already exists on disk".to_string());
        }

        items.push(RenamePreviewItem {
            old_path: f.path.clone(),
            old_name,
            new_path,
            new_name,
            changed,
            conflict,
        });
    }

    items
}

pub fn apply_rename(ops: &[RenameOp]) -> RenameResult {
    let mut renamed_count = 0usize;
    let mut errors = Vec::new();
    let mut updated_paths = Vec::new();

    for op in ops {
        let old_p = Path::new(&op.old_path);
        let new_p = Path::new(&op.new_path);

        if op.old_path == op.new_path {
            updated_paths.push((op.old_path.clone(), op.new_path.clone()));
            continue;
        }
        if !old_p.exists() {
            errors.push(format!("Source missing: {}", op.old_path));
            continue;
        }
        let case_only = op.old_path.eq_ignore_ascii_case(&op.new_path);
        if !case_only && new_p.exists() {
            errors.push(format!("Destination already exists: {}", op.new_path));
            continue;
        }

        let res = if case_only {
            let tmp = old_p.with_extension("ztag_tmp_rename");
            std::fs::rename(old_p, &tmp).and_then(|_| std::fs::rename(&tmp, new_p))
        } else {
            std::fs::rename(old_p, new_p)
        };

        match res {
            Ok(()) => {
                renamed_count += 1;
                updated_paths.push((op.old_path.clone(), op.new_path.clone()));
            }
            Err(e) => {
                errors.push(format!("{} -> {}: {}", op.old_path, op.new_path, e));
            }
        }
    }

    RenameResult {
        renamed_count,
        errors,
        updated_paths,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_pattern_produces_artist_dash_title() {
        let inputs = vec![RenameInput {
            path: r"C:\Music\01_ugly_name.flac".into(),
            artist: "DJ Atomix".into(),
            title: "Only in My Dreams (Original Mix)".into(),
            album: "Only In My Dreams".into(),
            track: "01".into(),
            disc: "1".into(),
            year: "2026".into(),
        }];
        let preview = preview_rename(&inputs, DEFAULT_RENAME_PATTERN);
        assert_eq!(preview.len(), 1);
        assert_eq!(
            preview[0].new_name,
            "DJ Atomix - Only in My Dreams (Original Mix).flac"
        );
        assert!(preview[0].conflict.is_none());
        assert!(preview[0].changed);
    }

    #[test]
    fn protects_acdc_slash_and_sanitizes_illegal_chars() {
        assert_eq!(sanitize_filename_part("AC/DC: Live? *Best*"), "AC-DC_ Live_ _Best_");
        assert_eq!(format_track_padded("3/12", 2), "03");
        assert_eq!(format_track_padded("01", 2), "01");
    }

    #[test]
    fn evaluates_rename_modifiers() {
        assert_eq!(
            eval_rename_modifiers("[TITLECASE]only in my dreams[]"),
            "Only In My Dreams"
        );
        assert_eq!(eval_rename_modifiers("[ASCII]Été à Paris — Café[]"), "Ete a Paris — Cafe");
        assert_eq!(eval_rename_modifiers("[STRIP]!?,Hello! World?[]"), "Hello World");
        assert_eq!(eval_rename_modifiers("[FIRSTVALUE] , DJ Atomix, Unknown[]"), "DJ Atomix");
    }
}
