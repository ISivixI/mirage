//! Real app icons from the internet and from downloaded icon packs.
//!
//! * Online: Iconify (https://iconify.design), a free, open-source icon library with
//!   full-colour logos for popular apps. No account or key is needed.
//! * Packs: a .zip or folder of icons downloaded from anywhere (e.g. IconScout); files
//!   are matched to apps by name.
//!
//! Everything chosen is saved under %LOCALAPPDATA%\Mirage so it keeps working offline.

use std::hash::{Hash, Hasher};
use std::io::Read;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::platform::shell::Rgba;
use crate::platform::sys;

const API: &str = "https://api.iconify.design";
/// Full-colour logo collections, best first. "skill-icons" are rounded app tiles.
pub const COLOR_SETS: &[&str] = &[
    "skill-icons",
    "logos",
    "devicon",
    "vscode-icons",
    "flat-color-icons",
    "material-icon-theme",
];

/// What goes behind a downloaded logo so it looks like an app icon.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tile {
    Light,
    Dark,
    None,
}

pub fn local_dir() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(crate::config::config_dir)
        .join("Mirage")
}

pub fn online_dir() -> PathBuf {
    local_dir().join("online-icons")
}

fn hash_of(s: &str) -> String {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    s.hash(&mut h);
    format!("{:016x}", h.finish())
}

fn url_encode(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'_' | b'.' => (b as char).to_string(),
            b' ' => "%20".into(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

#[derive(Deserialize)]
struct SearchResponse {
    #[serde(default)]
    icons: Vec<String>,
}

/// Searches the colour logo collections. Returns ids like "logos:spotify-icon".
pub fn search(query: &str, limit: usize) -> Option<Vec<String>> {
    let url = format!(
        "{API}/search?query={}&limit={limit}&prefixes={}",
        url_encode(query.trim()),
        COLOR_SETS.join(",")
    );
    let _ = std::fs::create_dir_all(online_dir());
    let tmp = online_dir().join(format!("search-{}.json", hash_of(&url)));
    if !sys::download(&url, &tmp) {
        return None;
    }
    let text = std::fs::read_to_string(&tmp).ok();
    let _ = std::fs::remove_file(&tmp);
    let resp: SearchResponse = serde_json::from_str(&text?).ok()?;
    let mut icons = resp.icons;
    icons
        .retain(|i| !i.contains("wordmark") && !i.contains("folder-type") && !i.ends_with("-text"));
    // Best collections first, keeping the API's relevance order within each.
    icons.sort_by_key(|i| set_rank(i));
    Some(icons)
}

fn set_rank(icon: &str) -> usize {
    let prefix = icon.split(':').next().unwrap_or("");
    COLOR_SETS
        .iter()
        .position(|s| *s == prefix)
        .unwrap_or(COLOR_SETS.len())
}

/// Downloads (once) and returns the SVG for an Iconify id.
fn svg_file(icon: &str) -> Option<PathBuf> {
    let (prefix, name) = icon.split_once(':')?;
    let dir = online_dir().join("svg");
    let _ = std::fs::create_dir_all(&dir);
    let file = dir.join(format!("{prefix}__{name}.svg"));
    if file.is_file() {
        return Some(file);
    }
    let url = format!("{API}/{prefix}/{name}.svg");
    sys::download(&url, &file)
        .then_some(file)
        .filter(|f| f.is_file())
}

/// Rasterises SVG data into a `size`×`size` box (premultiplied → straight RGBA).
pub fn render_svg(data: &[u8], size: u32, inset: f32) -> Option<Vec<u8>> {
    use resvg::{tiny_skia, usvg};
    let tree =
        usvg::Tree::from_data(data, &usvg::Options::default(), &usvg::Resolvers::default()).ok()?;
    let mut pixmap = tiny_skia::Pixmap::new(size, size)?;
    let s = tree.size();
    let box_size = size as f32 * (1.0 - 2.0 * inset);
    let scale = (box_size / s.width()).min(box_size / s.height());
    let tx = (size as f32 - s.width() * scale) / 2.0;
    let ty = (size as f32 - s.height() * scale) / 2.0;
    resvg::render(
        &tree,
        tiny_skia::Transform::from_row(scale, 0.0, 0.0, scale, tx, ty),
        &mut pixmap.as_mut(),
    );
    let mut px = pixmap.take();
    for p in px.chunks_exact_mut(4) {
        let a = p[3] as u32;
        if a > 0 && a < 255 {
            for c in &mut p[..3] {
                *c = ((*c as u32 * 255 + a / 2) / a).min(255) as u8;
            }
        }
    }
    Some(px)
}

/// Draws `logo` (straight RGBA, same size) over a rounded app tile.
fn on_tile(logo: Vec<u8>, size: usize, tile: Tile) -> Vec<u8> {
    let (top, bottom): ([f32; 3], [f32; 3]) = match tile {
        Tile::Light => ([255.0, 255.0, 255.0], [236.0, 238.0, 243.0]),
        Tile::Dark => ([58.0, 58.0, 66.0], [24.0, 24.0, 28.0]),
        Tile::None => return logo,
    };
    let mask = crate::iconlib::tile_mask_sized(size);
    let mut out = vec![0u8; size * size * 4];
    for y in 0..size {
        let t = y as f32 / (size - 1) as f32;
        for x in 0..size {
            let i = y * size + x;
            let ta = mask[i] as f32 / 255.0;
            let o = i * 4;
            let la = logo[o + 3] as f32 / 255.0;
            for k in 0..3 {
                let bg = top[k] + (bottom[k] - top[k]) * t;
                let c = bg * ta * (1.0 - la) + logo[o + k] as f32 * la;
                let a = ta * (1.0 - la) + la;
                out[o + k] = if a > 0.0 {
                    (c / a).clamp(0.0, 255.0) as u8
                } else {
                    0
                };
            }
            out[o + 3] = ((ta * (1.0 - la) + la) * 255.0).clamp(0.0, 255.0) as u8;
        }
    }
    out
}

/// skill-icons are already full app tiles; everything else gets the chosen tile.
fn tile_for(icon: &str, tile: Tile) -> (Tile, f32) {
    if icon.starts_with("skill-icons:") || tile == Tile::None {
        (Tile::None, 0.04)
    } else {
        (tile, 0.2)
    }
}

/// Renders an Iconify icon ready to show in the dock / Launchpad.
pub fn render_icon(icon: &str, size: u32, tile: Tile) -> Option<Rgba> {
    let data = std::fs::read(svg_file(icon)?).ok()?;
    let (tile, inset) = tile_for(icon, tile);
    let logo = render_svg(&data, size, inset)?;
    let pixels = on_tile(logo, size as usize, tile);
    Some(Rgba {
        width: size as usize,
        height: size as usize,
        pixels,
        premultiplied: false,
    })
}

/// Renders an icon at full size and saves it as a PNG for an app; returns the file.
pub fn save_icon(icon: &str, tile: Tile) -> Option<PathBuf> {
    let img = render_icon(icon, 256, tile)?;
    let dir = online_dir().join("png");
    let _ = std::fs::create_dir_all(&dir);
    let file = dir.join(format!("{}.png", hash_of(&format!("{icon}{tile:?}"))));
    let buf = image::RgbaImage::from_raw(256, 256, img.pixels)?;
    buf.save_with_format(&file, image::ImageFormat::Png).ok()?;
    Some(file)
}

// ---------------------------------------------------------------------------
// Matching app names to icons
// ---------------------------------------------------------------------------

const GENERIC: &[&str] = &[
    "microsoft",
    "google",
    "the",
    "for",
    "app",
    "apps",
    "desktop",
    "client",
    "windows",
    "x64",
    "x86",
    "64",
    "32",
    "bit",
    "beta",
    "preview",
    "launcher",
    "pc",
    "edition",
    "for",
    "and",
];

fn words(name: &str) -> Vec<String> {
    let lower = name.to_lowercase();
    // Drop anything in brackets: "Python 3.13 (64-bit)".
    let mut clean = String::new();
    let mut depth = 0;
    for c in lower.chars() {
        match c {
            '(' | '[' => depth += 1,
            ')' | ']' => depth = (depth - 1).max(0),
            _ if depth == 0 => clean.push(if c.is_alphanumeric() { c } else { ' ' }),
            _ => {}
        }
    }
    clean
        .split_whitespace()
        .filter(|w| !GENERIC.contains(w) && !w.chars().all(|c| c.is_ascii_digit() || c == '.'))
        .map(str::to_string)
        .collect()
}

/// Picks the best colour icon for an app name, or None if nothing clearly matches.
pub fn best_match(app_name: &str) -> Option<String> {
    let w = words(app_name);
    if w.is_empty() {
        return None;
    }
    let results = search(&w.join(" "), 64)?;
    let joined = w.join("");
    results
        .into_iter()
        .filter_map(|icon| {
            let name = icon.split(':').nth(1)?.to_string();
            let core = [
                "-icon",
                "-dark",
                "-light",
                "-original",
                "-plain",
                "-logo",
                "-colored",
            ]
            .iter()
            .fold(name.clone(), |n, s| n.replace(s, ""));
            let tokens: Vec<&str> = core.split('-').filter(|t| !t.is_empty()).collect();
            let compact: String = tokens.concat();
            // Every meaningful word of the app's name must be in the icon's name.
            let all = w
                .iter()
                .all(|word| tokens.contains(&word.as_str()) || compact.contains(word.as_str()));
            if !all && compact != joined {
                return None;
            }
            let extra = tokens.len().saturating_sub(w.len());
            let symbol_bonus = if name.ends_with("-icon") || icon.starts_with("skill-icons:") {
                0
            } else {
                1
            };
            let dark_pref = if name.ends_with("-light") { 1 } else { 0 };
            Some((
                set_rank(&icon) * 4 + extra * 3 + symbol_bonus + dark_pref,
                icon,
            ))
        })
        .min_by_key(|(score, _)| *score)
        .map(|(_, icon)| icon)
}

// ---------------------------------------------------------------------------
// Icon packs (.zip or folder)
// ---------------------------------------------------------------------------

const IMAGE_EXT: &[&str] = &["png", "svg", "ico", "jpg", "jpeg", "webp", "bmp"];
const PACK_JUNK: &[&str] = &[
    "icon",
    "icons",
    "logo",
    "logos",
    "macos",
    "mac",
    "osx",
    "bigsur",
    "big",
    "sur",
    "monterey",
    "ventura",
    "sonoma",
    "sequoia",
    "tahoe",
    "app",
    "flat",
    "3d",
    "color",
    "colour",
    "round",
    "rounded",
    "squircle",
    "glass",
    "liquid",
    "style",
    "free",
    "png",
    "svg",
    "dark",
    "light",
    "512x512",
    "1024x1024",
    "256x256",
];

fn pack_key(stem: &str) -> String {
    stem.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|t| {
            !t.is_empty() && !PACK_JUNK.contains(t) && !t.chars().all(|c| c.is_ascii_digit())
        })
        .collect::<Vec<_>>()
        .concat()
}

fn app_key(name: &str) -> String {
    words(name).concat()
}

struct PackFile {
    key: String,
    ext: String,
    /// Bytes for zip entries; path for folder files.
    data: Option<Vec<u8>>,
    path: Option<PathBuf>,
    size: u64,
}

fn collect_folder(dir: &Path, depth: usize, out: &mut Vec<PackFile>) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            if depth < 6 {
                collect_folder(&p, depth + 1, out);
            }
            continue;
        }
        let ext = p
            .extension()
            .map(|x| x.to_string_lossy().to_lowercase())
            .unwrap_or_default();
        if !IMAGE_EXT.contains(&ext.as_str()) {
            continue;
        }
        let stem = p
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_default();
        let size = e.metadata().map(|m| m.len()).unwrap_or(0);
        out.push(PackFile {
            key: pack_key(&stem),
            ext,
            data: None,
            path: Some(p),
            size,
        });
    }
}

fn collect_zip(file: &Path, out: &mut Vec<PackFile>) -> bool {
    let Ok(f) = std::fs::File::open(file) else {
        return false;
    };
    let Ok(mut zip) = zip::ZipArchive::new(f) else {
        return false;
    };
    for i in 0..zip.len() {
        let Ok(mut entry) = zip.by_index(i) else {
            continue;
        };
        if entry.is_dir() || entry.size() > 20 * 1024 * 1024 {
            continue;
        }
        let name = entry.name().replace('\\', "/");
        let fname = name.rsplit('/').next().unwrap_or(&name).to_string();
        let path = Path::new(&fname);
        let ext = path
            .extension()
            .map(|x| x.to_string_lossy().to_lowercase())
            .unwrap_or_default();
        if !IMAGE_EXT.contains(&ext.as_str()) || fname.starts_with("._") {
            continue;
        }
        let stem = path
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_default();
        let mut buf = Vec::new();
        if entry.read_to_end(&mut buf).is_ok() {
            let size = buf.len() as u64;
            out.push(PackFile {
                key: pack_key(&stem),
                ext,
                data: Some(buf),
                path: None,
                size,
            });
        }
    }
    true
}

/// Matches a pack's files to apps and saves the matches. Returns (app id, icon file).
pub fn import_pack(source: &Path, apps: &[(String, String)]) -> Option<Vec<(String, PathBuf)>> {
    let mut files = Vec::new();
    if source.is_dir() {
        collect_folder(source, 0, &mut files);
    } else if !collect_zip(source, &mut files) {
        return None;
    }
    let pack_name = source
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "pack".into());
    let dest = local_dir()
        .join("icon-packs")
        .join(hash_of(&source.to_string_lossy()) + "-" + &pack_key(&pack_name));
    let _ = std::fs::create_dir_all(&dest);

    let ext_rank = |e: &str| match e {
        "png" => 0,
        "svg" => 1,
        "ico" => 2,
        "webp" => 3,
        _ => 4,
    };
    let mut out = Vec::new();
    for (id, name) in apps {
        let key = app_key(name);
        if key.len() < 3 {
            continue;
        }
        let best = files
            .iter()
            .filter(|f| !f.key.is_empty())
            .filter_map(|f| {
                let quality = if f.key == key {
                    0
                } else if key.len() >= 4
                    && f.key.len() >= 4
                    && (f.key.starts_with(&key) || key.starts_with(&f.key))
                {
                    1 + f.key.len().abs_diff(key.len())
                } else {
                    return None;
                };
                Some(((quality, ext_rank(&f.ext), u64::MAX - f.size), f))
            })
            .min_by_key(|(score, _)| *score)
            .map(|(_, f)| f);
        let Some(f) = best else { continue };
        let target = dest.join(format!("{}.png", hash_of(id)));
        let bytes = match (&f.data, &f.path) {
            (Some(d), _) => d.clone(),
            (None, Some(p)) => match std::fs::read(p) {
                Ok(b) => b,
                Err(_) => continue,
            },
            _ => continue,
        };
        let saved = if f.ext == "svg" {
            render_svg(&bytes, 256, 0.02)
                .and_then(|px| image::RgbaImage::from_raw(256, 256, px))
                .and_then(|img| img.save_with_format(&target, image::ImageFormat::Png).ok())
                .is_some()
        } else {
            image::load_from_memory(&bytes)
                .ok()
                .map(|img| img.resize_to_fill(256, 256, image::imageops::FilterType::Lanczos3))
                .and_then(|img| {
                    img.to_rgba8()
                        .save_with_format(&target, image::ImageFormat::Png)
                        .ok()
                })
                .is_some()
        };
        if saved {
            out.push((id.clone(), target));
        }
    }
    Some(out)
}
