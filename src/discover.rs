//! Finds apps that aren't in Start's list so they can be added to Launchpad in one
//! click: Steam and Epic games, desktop shortcuts and installed programs.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use crate::config::{path_id, url_id};
use crate::platform::sys::{self, Hive};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Source {
    Steam,
    Epic,
    Desktop,
    Installed,
    StartMenu,
}

#[derive(Clone, Debug)]
pub struct Found {
    pub id: String,
    pub name: String,
    pub source: Source,
    /// Image file, or a path the shell can draw an icon for.
    pub icon: Option<String>,
}

pub fn discover() -> Vec<Found> {
    let mut all = Vec::new();
    all.extend(steam());
    all.extend(epic());
    all.extend(desktop_shortcuts());
    all.extend(installed_programs());
    let mut seen = HashSet::new();
    all.retain(|f| seen.insert(f.name.to_lowercase()));
    all.sort_by(|a, b| {
        a.source
            .cmp(&b.source)
            .then(a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    all
}

/// Value of `"key"  "value"` lines in Valve's text formats.
fn vdf_values(text: &str, key: &str) -> Vec<String> {
    let needle = format!("\"{key}\"");
    text.lines()
        .filter_map(|l| {
            let l = l.trim();
            let rest = l.strip_prefix(&needle)?.trim();
            let v = rest.strip_prefix('"')?.strip_suffix('"')?;
            Some(v.replace("\\\\", "\\"))
        })
        .collect()
}

fn steam_root() -> Option<PathBuf> {
    let from_reg = sys::reg_string(
        Hive::CurrentUser,
        "Software\\Valve\\Steam",
        "SteamPath",
        false,
    )
    .map(|p| PathBuf::from(p.replace('/', "\\")));
    from_reg
        .into_iter()
        .chain([
            PathBuf::from("C:\\Program Files (x86)\\Steam"),
            PathBuf::from("C:\\Program Files\\Steam"),
        ])
        .find(|p| p.join("steamapps").is_dir())
}

fn steam_art(root: &Path, appid: &str) -> Option<String> {
    let cache = root.join("appcache").join("librarycache");
    let wanted = ["library_600x900.jpg", "library_capsule.jpg", "header.jpg"];
    let dir = cache.join(appid);
    for w in wanted {
        // Newer clients: librarycache/<appid>/[hash/]file ; older: librarycache/<appid>_file
        let direct = dir.join(w);
        if direct.is_file() {
            return Some(direct.to_string_lossy().into());
        }
        if let Ok(rd) = std::fs::read_dir(&dir) {
            for e in rd.flatten() {
                let nested = e.path().join(w);
                if nested.is_file() {
                    return Some(nested.to_string_lossy().into());
                }
            }
        }
        let legacy = cache.join(format!("{appid}_{w}"));
        if legacy.is_file() {
            return Some(legacy.to_string_lossy().into());
        }
    }
    None
}

fn steam() -> Vec<Found> {
    let mut out = Vec::new();
    let Some(root) = steam_root() else { return out };
    let mut libs = vec![root.clone()];
    if let Ok(text) = std::fs::read_to_string(root.join("steamapps").join("libraryfolders.vdf")) {
        libs.extend(vdf_values(&text, "path").into_iter().map(PathBuf::from));
    }
    let mut seen = HashSet::new();
    for lib in libs {
        let Ok(rd) = std::fs::read_dir(lib.join("steamapps")) else {
            continue;
        };
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            if !(name.starts_with("appmanifest_") && name.ends_with(".acf")) {
                continue;
            }
            let Ok(text) = std::fs::read_to_string(e.path()) else {
                continue;
            };
            let (Some(appid), Some(title)) = (
                vdf_values(&text, "appid").into_iter().next(),
                vdf_values(&text, "name").into_iter().next(),
            ) else {
                continue;
            };
            let lower = title.to_lowercase();
            let tool = appid == "228980"
                || [
                    "redistributable",
                    "steamworks",
                    "proton",
                    "steam linux runtime",
                    "dedicated server",
                    "sdk",
                ]
                .iter()
                .any(|w| lower.contains(w));
            if tool || !seen.insert(appid.clone()) {
                continue;
            }
            out.push(Found {
                id: url_id(&format!("steam://rungameid/{appid}")),
                name: title,
                source: Source::Steam,
                icon: steam_art(&root, &appid),
            });
        }
    }
    out
}

fn epic() -> Vec<Found> {
    let mut out = Vec::new();
    let dir = Path::new("C:\\ProgramData\\Epic\\EpicGamesLauncher\\Data\\Manifests");
    let Ok(rd) = std::fs::read_dir(dir) else {
        return out;
    };
    for e in rd.flatten() {
        if e.path().extension().map(|x| x != "item").unwrap_or(true) {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(e.path()) else {
            continue;
        };
        let Ok(v) = serde_json::from_str::<serde_json::Value>(&text) else {
            continue;
        };
        let s = |k: &str| v.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string();
        if v.get("bIsIncompleteInstall")
            .and_then(|x| x.as_bool())
            .unwrap_or(false)
        {
            continue;
        }
        let name = s("DisplayName");
        let (ns, item, appname) = (
            s("MainGameCatalogNamespace"),
            s("MainGameCatalogItemId"),
            s("MainGameAppName"),
        );
        let (ns, item, appname) = if appname.is_empty() {
            (s("CatalogNamespace"), s("CatalogItemId"), s("AppName"))
        } else {
            (ns, item, appname)
        };
        if name.is_empty() || appname.is_empty() {
            continue;
        }
        let exe = Path::new(&s("InstallLocation")).join(s("LaunchExecutable"));
        out.push(Found {
            id: url_id(&format!(
                "com.epicgames.launcher://apps/{ns}%3A{item}%3A{appname}?action=launch&silent=true"
            )),
            name,
            source: Source::Epic,
            icon: exe.is_file().then(|| exe.to_string_lossy().to_string()),
        });
    }
    out
}

fn desktop_shortcuts() -> Vec<Found> {
    let mut dirs = Vec::new();
    if let Some(home) = std::env::var_os("USERPROFILE") {
        let home = PathBuf::from(home);
        dirs.push(home.join("Desktop"));
        dirs.push(home.join("OneDrive").join("Desktop"));
    }
    if let Some(public) = std::env::var_os("PUBLIC") {
        dirs.push(PathBuf::from(public).join("Desktop"));
    }
    let mut out = Vec::new();
    for d in dirs {
        let Ok(rd) = std::fs::read_dir(&d) else {
            continue;
        };
        for e in rd.flatten() {
            let p = e.path();
            let ext = p
                .extension()
                .map(|x| x.to_string_lossy().to_lowercase())
                .unwrap_or_default();
            if !matches!(ext.as_str(), "lnk" | "url" | "exe") {
                continue;
            }
            let name = p
                .file_stem()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_default();
            let path = p.to_string_lossy().to_string();
            out.push(Found {
                id: path_id(&path),
                name,
                source: Source::Desktop,
                icon: Some(path),
            });
        }
    }
    out
}

fn installed_programs() -> Vec<Found> {
    const UNINSTALL: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall";
    const JUNK: &[&str] = &[
        "update",
        "redistributable",
        "runtime",
        "driver",
        "sdk",
        "visual c++",
        ".net",
        "hotfix",
        "service pack",
        "language pack",
        "webview2",
        "bootstrapper",
        "helper",
        "prerequisite",
        "uninstall",
    ];
    let mut out = Vec::new();
    let sources = [
        (Hive::LocalMachine, false),
        (Hive::LocalMachine, true),
        (Hive::CurrentUser, false),
    ];
    for (hive, wow) in sources {
        let hive_of = || match hive {
            Hive::CurrentUser => Hive::CurrentUser,
            Hive::LocalMachine => Hive::LocalMachine,
        };
        for sub in sys::reg_subkeys(hive_of(), UNINSTALL, wow) {
            let key = format!("{UNINSTALL}\\{sub}");
            let Some(name) = sys::reg_string(hive_of(), &key, "DisplayName", wow) else {
                continue;
            };
            if sys::reg_dword(hive_of(), &key, "SystemComponent", wow) == Some(1)
                || sys::reg_string(hive_of(), &key, "ParentKeyName", wow).is_some()
            {
                continue;
            }
            let lower = name.to_lowercase();
            if JUNK.iter().any(|j| lower.contains(j)) {
                continue;
            }
            let Some(icon) = sys::reg_string(hive_of(), &key, "DisplayIcon", wow) else {
                continue;
            };
            let exe = clean_icon_path(&icon);
            let exe_lower = exe.to_lowercase();
            if !exe_lower.ends_with(".exe")
                || exe_lower.contains("unins")
                || !Path::new(&exe).is_file()
            {
                continue;
            }
            out.push(Found {
                id: path_id(&exe),
                name,
                source: Source::Installed,
                icon: Some(exe),
            });
        }
    }
    out
}

/// `"C:\x\app.exe",0` -> `C:\x\app.exe`
fn clean_icon_path(s: &str) -> String {
    let s = s.trim();
    let s = match s.rfind(',') {
        Some(i)
            if s[i + 1..]
                .trim()
                .trim_start_matches('-')
                .chars()
                .all(|c| c.is_ascii_digit()) =>
        {
            &s[..i]
        }
        _ => s,
    };
    s.trim().trim_matches('"').to_string()
}
