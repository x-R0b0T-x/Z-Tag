use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::Path;
use std::time::Duration;
use ztag_core::cover::inspect_image_header;

const BROWSER_UA: &str =
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CoverSearchResult {
    pub id: String,
    pub source: String,
    pub artist: String,
    pub album: String,
    pub year: String,
    pub preview_url: String,
    pub full_url: String,
    pub local_path: Option<String>,
    pub width: u32,
    pub height: u32,
    pub format: String,
}

fn build_client(timeout_secs: u64, browser_ua: bool) -> Option<reqwest::Client> {
    let ua = if browser_ua {
        BROWSER_UA
    } else {
        "Z-Tag/1.0 (+https://github.com/audiotoolz)"
    };
    reqwest::Client::builder()
        .user_agent(ua)
        .timeout(Duration::from_secs(timeout_secs))
        .build()
        .ok()
}

fn html_unescape(s: &str) -> String {
    s.replace("&quot;", "\"")
        .replace("&amp;", "&")
        .replace("&#39;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&#x27;", "'")
}

/// Scans the album's local folder (non-recursive) for existing image covers (e.g. cover.jpg, folder.png).
fn scan_local_folder_covers(folder: &str) -> Vec<CoverSearchResult> {
    let trimmed = folder.trim();
    if trimmed.is_empty() {
        return Vec::new();
    }
    let dir = Path::new(trimmed);
    if !dir.is_dir() {
        return Vec::new();
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };

    let mut out = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|s| s.to_ascii_lowercase())
            .unwrap_or_default();
        if !matches!(ext.as_str(), "jpg" | "jpeg" | "png" | "webp") {
            continue;
        }
        let Ok(bytes) = std::fs::read(&path) else {
            continue;
        };
        if bytes.len() > 15 * 1024 * 1024 {
            continue;
        }
        let Some((w, h, mime, fmt_label)) = inspect_image_header(&bytes) else {
            continue;
        };
        if w < 200 || h < 200 {
            continue;
        }
        let file_name = path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        let data_url = format!("data:{};base64,{}", mime, BASE64.encode(&bytes));
        let path_str = path.to_string_lossy().to_string();

        out.push(CoverSearchResult {
            id: format!("local-{}", file_name),
            source: "Folder".to_string(),
            artist: String::new(),
            album: file_name,
            year: String::new(),
            preview_url: data_url,
            full_url: path_str.clone(),
            local_path: Some(path_str),
            width: w,
            height: h,
            format: fmt_label.to_string(),
        });
    }
    out
}

async fn search_apple_music(query: &str) -> Vec<CoverSearchResult> {
    let Some(client) = build_client(8, false) else {
        return Vec::new();
    };
    let mut results = Vec::new();
    let encoded = urlencoding::encode(query);

    for (entity, limit) in [("album", 16), ("song", 8)] {
        if entity == "song" && results.len() >= 6 {
            break;
        }
        let url = format!(
            "https://itunes.apple.com/search?term={}&entity={}&limit={}",
            encoded, entity, limit
        );
        let Ok(resp) = client.get(&url).send().await else {
            continue;
        };
        let Ok(json) = resp.json::<serde_json::Value>().await else {
            continue;
        };
        let Some(items) = json.get("results").and_then(|v| v.as_array()) else {
            continue;
        };
        for item in items {
            let Some(art100) = item.get("artworkUrl100").and_then(|v| v.as_str()) else {
                continue;
            };
            let preview_url = art100.replace("100x100bb.jpg", "400x400bb.jpg");
            let full_url = art100.replace("100x100bb.jpg", "1400x1400bb.png");
            let artist = item
                .get("artistName")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let album = item
                .get("collectionName")
                .or_else(|| item.get("trackName"))
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let year = item
                .get("releaseDate")
                .and_then(|v| v.as_str())
                .and_then(|d| d.get(0..4))
                .unwrap_or("")
                .to_string();
            let id = format!(
                "am-{}-{}",
                item.get("collectionId")
                    .or_else(|| item.get("trackId"))
                    .and_then(|v| v.as_i64())
                    .unwrap_or(0),
                results.len()
            );

            results.push(CoverSearchResult {
                id,
                source: "Apple Music".to_string(),
                artist,
                album,
                year,
                preview_url,
                full_url,
                local_path: None,
                width: 1400,
                height: 1400,
                format: "PNG".to_string(),
            });
        }
    }

    results
}

async fn search_deezer(query: &str) -> Vec<CoverSearchResult> {
    let Some(client) = build_client(8, false) else {
        return Vec::new();
    };
    let mut results = Vec::new();
    let encoded = urlencoding::encode(query);

    let album_url = format!("https://api.deezer.com/search/album?q={}&limit=16", encoded);
    if let Ok(resp) = client.get(&album_url).send().await {
        if let Ok(json) = resp.json::<serde_json::Value>().await {
            if let Some(items) = json.get("data").and_then(|v| v.as_array()) {
                for item in items {
                    let cover_xl = item.get("cover_xl").and_then(|v| v.as_str()).unwrap_or("");
                    let preview = item
                        .get("cover_big")
                        .or_else(|| item.get("cover_medium"))
                        .and_then(|v| v.as_str())
                        .unwrap_or(cover_xl);
                    if cover_xl.is_empty() && preview.is_empty() {
                        continue;
                    }
                    let artist = item
                        .get("artist")
                        .and_then(|a| a.get("name"))
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();
                    let album = item
                        .get("title")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();
                    let id = format!(
                        "dz-{}",
                        item.get("id").and_then(|v| v.as_i64()).unwrap_or(0)
                    );
                    results.push(CoverSearchResult {
                        id,
                        source: "Deezer".to_string(),
                        artist,
                        album,
                        year: String::new(),
                        preview_url: preview.to_string(),
                        full_url: cover_xl.to_string(),
                        local_path: None,
                        width: 1000,
                        height: 1000,
                        format: "JPG".to_string(),
                    });
                }
            }
        }
    }

    if results.len() < 4 {
        let track_url = format!("https://api.deezer.com/search/track?q={}&limit=8", encoded);
        if let Ok(resp) = client.get(&track_url).send().await {
            if let Ok(json) = resp.json::<serde_json::Value>().await {
                if let Some(items) = json.get("data").and_then(|v| v.as_array()) {
                    for item in items {
                        let Some(alb) = item.get("album") else {
                            continue;
                        };
                        let cover_xl = alb.get("cover_xl").and_then(|v| v.as_str()).unwrap_or("");
                        let preview = alb
                            .get("cover_big")
                            .or_else(|| alb.get("cover_medium"))
                            .and_then(|v| v.as_str())
                            .unwrap_or(cover_xl);
                        if cover_xl.is_empty() && preview.is_empty() {
                            continue;
                        }
                        let artist = item
                            .get("artist")
                            .and_then(|a| a.get("name"))
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .to_string();
                        let album = alb
                            .get("title")
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .to_string();
                        let id = format!(
                            "dzt-{}",
                            alb.get("id").and_then(|v| v.as_i64()).unwrap_or(0)
                        );
                        results.push(CoverSearchResult {
                            id,
                            source: "Deezer".to_string(),
                            artist,
                            album,
                            year: String::new(),
                            preview_url: preview.to_string(),
                            full_url: cover_xl.to_string(),
                            local_path: None,
                            width: 1000,
                            height: 1000,
                            format: "JPG".to_string(),
                        });
                    }
                }
            }
        }
    }

    results
}

async fn search_musicbrainz(
    artist: &str,
    album: &str,
    catalog: &str,
    upc: &str,
) -> Vec<CoverSearchResult> {
    let Some(client) = build_client(6, false) else {
        return Vec::new();
    };
    let mut query_parts = Vec::new();
    if !upc.trim().is_empty() {
        let digits: String = upc.chars().filter(|c| c.is_ascii_digit()).collect();
        if !digits.is_empty() {
            query_parts.push(format!("barcode:{}", digits));
        }
    }
    if query_parts.is_empty() && !catalog.trim().is_empty() {
        query_parts.push(format!("catno:\"{}\"", catalog.trim()));
    }
    if query_parts.is_empty() {
        if !artist.trim().is_empty() {
            query_parts.push(format!("artist:\"{}\"", artist.trim()));
        }
        if !album.trim().is_empty() {
            query_parts.push(format!("release:\"{}\"", album.trim()));
        }
    }
    if query_parts.is_empty() {
        return Vec::new();
    }

    let q = query_parts.join(" AND ");
    let url = format!(
        "https://musicbrainz.org/ws/2/release/?query={}&fmt=json&limit=4",
        urlencoding::encode(&q)
    );
    let Ok(resp) = client.get(&url).send().await else {
        return Vec::new();
    };
    if !resp.status().is_success() {
        return Vec::new();
    }
    let Ok(json) = resp.json::<serde_json::Value>().await else {
        return Vec::new();
    };
    let Some(releases) = json.get("releases").and_then(|v| v.as_array()) else {
        return Vec::new();
    };

    let mut results = Vec::new();
    for rel in releases {
        let Some(mbid) = rel.get("id").and_then(|v| v.as_str()) else {
            continue;
        };
        let caa_url = format!("https://coverartarchive.org/release/{}", mbid);
        let Ok(caa_resp) = client.get(&caa_url).send().await else {
            continue;
        };
        if !caa_resp.status().is_success() {
            continue;
        }
        let Ok(caa_json) = caa_resp.json::<serde_json::Value>().await else {
            continue;
        };
        let Some(images) = caa_json.get("images").and_then(|v| v.as_array()) else {
            continue;
        };
        let front = images
            .iter()
            .find(|img| img.get("front").and_then(|f| f.as_bool()).unwrap_or(false))
            .or_else(|| images.first());
        let Some(img) = front else {
            continue;
        };
        let Some(full_url) = img.get("image").and_then(|v| v.as_str()) else {
            continue;
        };
        let preview_url = img
            .get("thumbnails")
            .and_then(|th| th.get("500").or_else(|| th.get("large")).or_else(|| th.get("small")))
            .and_then(|v| v.as_str())
            .unwrap_or(full_url);

        let artist_name = rel
            .get("artist-credit")
            .and_then(|ac| ac.as_array())
            .and_then(|arr| arr.first())
            .and_then(|a| a.get("name"))
            .and_then(|v| v.as_str())
            .unwrap_or(artist)
            .to_string();
        let album_title = rel
            .get("title")
            .and_then(|v| v.as_str())
            .unwrap_or(album)
            .to_string();
        let year = rel
            .get("date")
            .and_then(|v| v.as_str())
            .and_then(|d| d.get(0..4))
            .unwrap_or("")
            .to_string();
        let fmt = if full_url.to_ascii_lowercase().ends_with(".png") {
            "PNG"
        } else {
            "JPG"
        };

        results.push(CoverSearchResult {
            id: format!("mb-{}", mbid),
            source: "MusicBrainz".to_string(),
            artist: artist_name,
            album: album_title,
            year,
            preview_url: preview_url.to_string(),
            full_url: full_url.to_string(),
            local_path: None,
            width: 0,
            height: 0,
            format: fmt.to_string(),
        });
    }

    results
}

fn parse_bing_m_blocks(html: &str, max_items: usize, id_prefix: &str) -> Vec<CoverSearchResult> {
    let mut out = Vec::new();
    let needle = "m=\"{&quot;";
    let mut pos = 0;
    while out.len() < max_items {
        let Some(start_rel) = html[pos..].find(needle) else {
            break;
        };
        let attr_start = pos + start_rel + 3; // after m="
        let Some(end_rel) = html[attr_start..].find('"') else {
            break;
        };
        let raw_attr = &html[attr_start..attr_start + end_rel];
        pos = attr_start + end_rel + 1;

        let decoded = html_unescape(raw_attr);
        let Ok(val) = serde_json::from_str::<serde_json::Value>(&decoded) else {
            continue;
        };
        let Some(murl) = val.get("murl").and_then(|v| v.as_str()) else {
            continue;
        };
        if !murl.starts_with("http://") && !murl.starts_with("https://") {
            continue;
        }
        let lower_url = murl.to_ascii_lowercase();
        if lower_url.contains("fbsbx.com") || lower_url.contains("lookaside") {
            continue;
        }
        let turl = val
            .get("turl")
            .and_then(|v| v.as_str())
            .filter(|s| s.starts_with("http"))
            .unwrap_or(murl);
        let title = val
            .get("t")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string();

        let source = if lower_url.contains("discogs.com") {
            "Discogs"
        } else if lower_url.contains("media-amazon.com") || lower_url.contains("ssl-images-amazon") {
            "Amazon"
        } else {
            "Web"
        };
        let format = if lower_url.contains(".png") {
            "PNG"
        } else if lower_url.contains(".webp") {
            "WEBP"
        } else {
            "JPG"
        };

        out.push(CoverSearchResult {
            id: format!("{}-{}", id_prefix, out.len()),
            source: source.to_string(),
            artist: String::new(),
            album: title,
            year: String::new(),
            preview_url: turl.to_string(),
            full_url: murl.to_string(),
            local_path: None,
            width: 0,
            height: 0,
            format: format.to_string(),
        });
    }
    out
}

async fn search_bing_square_covers(query: &str, catalog: &str, upc: &str) -> Vec<CoverSearchResult> {
    let Some(client) = build_client(7, true) else {
        return Vec::new();
    };
    let q_album = format!(
        "https://www.bing.com/images/search?q={}&qft=+filterui:aspect-square&form=HDRSC2",
        urlencoding::encode(&format!("{} album cover", query))
    );
    let extra_term = if !upc.trim().is_empty() {
        format!("{} {} discogs", upc.trim(), query)
    } else if !catalog.trim().is_empty() {
        format!("{} {} discogs", catalog.trim(), query)
    } else {
        format!("{} discogs", query)
    };
    let q_discogs = format!(
        "https://www.bing.com/images/search?q={}&qft=+filterui:aspect-square&form=HDRSC2",
        urlencoding::encode(extra_term.trim())
    );

    let (r1, r2) = tokio::join!(client.get(&q_album).send(), client.get(&q_discogs).send());

    let mut out = Vec::new();
    if let Ok(resp) = r1 {
        if let Ok(html) = resp.text().await {
            out.extend(parse_bing_m_blocks(&html, 10, "bw"));
        }
    }
    if let Ok(resp) = r2 {
        if let Ok(html) = resp.text().await {
            out.extend(parse_bing_m_blocks(&html, 8, "bd"));
        }
    }
    out.truncate(14);
    out
}

fn relevance_score(item: &CoverSearchResult, query_lower: &str, tokens: &[String]) -> i32 {
    if item.local_path.is_some() {
        return 10_000;
    }
    let hay = format!("{} {}", item.artist, item.album).to_ascii_lowercase();
    let mut score = 0i32;
    if !query_lower.is_empty() && hay.contains(query_lower) {
        score += 100;
    }
    if !tokens.is_empty() {
        let matched = tokens.iter().filter(|tk| hay.contains(tk.as_str())).count();
        score += ((matched * 60) / tokens.len()) as i32;
    }
    if item.format.eq_ignore_ascii_case("PNG") {
        score += 10;
    }
    if item.source == "Discogs" || item.source == "Amazon" {
        score += 5;
    }
    score
}

pub async fn search_all_covers(
    artist: String,
    album: String,
    folder: String,
    catalog: String,
    upc: String,
) -> Vec<CoverSearchResult> {
    let local = scan_local_folder_covers(&folder);
    let query = format!("{} {}", artist.trim(), album.trim()).trim().to_string();

    if query.is_empty() && catalog.trim().is_empty() && upc.trim().is_empty() {
        return local;
    }

    let (am, dz, mb, web) = tokio::join!(
        search_apple_music(&query),
        search_deezer(&query),
        search_musicbrainz(&artist, &album, &catalog, &upc),
        search_bing_square_covers(&query, &catalog, &upc)
    );

    let mut seen = HashSet::new();
    let mut combined = Vec::new();
    for item in local
        .into_iter()
        .chain(web.into_iter())
        .chain(am.into_iter())
        .chain(mb.into_iter())
        .chain(dz.into_iter())
    {
        if seen.insert(item.full_url.clone()) {
            combined.push(item);
        }
    }

    let query_lower = query.to_ascii_lowercase();
    let tokens: Vec<String> = query_lower
        .split_whitespace()
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
        .collect();

    combined.sort_by(|a, b| {
        relevance_score(b, &query_lower, &tokens).cmp(&relevance_score(a, &query_lower, &tokens))
    });

    combined
}
