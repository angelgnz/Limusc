use std::collections::HashMap;
use std::path::{Path, PathBuf};

use crate::models::SystemPalette;

pub fn default_palette_path() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from(".config"))
        .join("limusc")
        .join("palette.json")
}

pub fn load_palette(custom_path: Option<&str>) -> SystemPalette {
    let path = custom_path
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(expand_tilde)
        .unwrap_or_else(default_palette_path);

    let source_path = path.to_string_lossy().into_owned();
    if !path.exists() {
        let mut fallback = SystemPalette::default();
        fallback.source_path = source_path;
        fallback.exists = false;
        return fallback;
    }

    let Ok(raw) = std::fs::read_to_string(&path) else {
        let mut fallback = SystemPalette::default();
        fallback.source_path = source_path;
        fallback.exists = false;
        return fallback;
    };

    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();

    let mut palette = if ext == "css" || raw.trim_start().starts_with(":root") {
        parse_css_palette(&raw)
    } else {
        parse_json_palette(&raw).unwrap_or_else(|| parse_css_palette(&raw))
    };

    palette.source_path = source_path;
    palette.exists = true;
    palette
}

fn expand_tilde(input: &str) -> PathBuf {
    if let Some(rest) = input.strip_prefix("~/") {
        if let Some(home) = dirs::home_dir() {
            return home.join(rest);
        }
    }
    Path::new(input).to_path_buf()
}

fn parse_json_palette(raw: &str) -> Option<SystemPalette> {
    let value: serde_json::Value = serde_json::from_str(raw).ok()?;
    let obj = value.as_object()?;
    let mut palette = SystemPalette::default();

    let pick = |keys: &[&str]| -> Option<String> {
        for k in keys {
            if let Some(v) = obj.get(*k).and_then(|v| v.as_str()) {
                if !v.trim().is_empty() {
                    return Some(v.trim().to_string());
                }
            }
        }
        None
    };

    if let Some(name) = pick(&["name", "theme"]) {
        palette.name = name;
    } else {
        palette.name = "Sistema (JSON)".to_string();
    }
    if let Some(v) = pick(&["primary", "accent", "color4"]) {
        palette.primary = v;
    }
    if let Some(v) = pick(&["onPrimary", "on_primary", "on-primary"]) {
        palette.on_primary = v;
    }
    if let Some(v) = pick(&["secondary", "color2"]) {
        palette.secondary = v;
    }
    if let Some(v) = pick(&["tertiary", "color3"]) {
        palette.tertiary = v;
    }
    if let Some(v) = pick(&["background", "bg"]) {
        palette.background = v;
    }
    if let Some(v) = pick(&["surface", "bg_alt"]) {
        palette.surface = v;
    }
    if let Some(v) = pick(&["surfaceContainer", "surface_container", "surface-container"]) {
        palette.surface_container = v;
    }
    if let Some(v) = pick(&["onSurface", "on_surface", "foreground", "fg"]) {
        palette.on_surface = v;
    }
    if let Some(v) = pick(&["onSurfaceVariant", "on_surface_variant", "muted"]) {
        palette.on_surface_variant = v;
    }
    if let Some(v) = pick(&["outlineVariant", "outline_variant", "border"]) {
        palette.outline_variant = v;
    }

    Some(palette)
}

fn parse_css_palette(raw: &str) -> SystemPalette {
    let mut vars: HashMap<String, String> = HashMap::new();
    for line in raw.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("--") {
            if let Some((k, v)) = rest.split_once(':') {
                let key = k.trim().to_ascii_lowercase();
                let val = v.trim().trim_end_matches(';').trim().to_string();
                if !val.is_empty() {
                    vars.insert(key, val);
                }
            }
        }
    }

    let mut palette = SystemPalette::default();
    palette.name = "Sistema (CSS)".to_string();
    let get = |keys: &[&str]| -> Option<String> {
        keys.iter().find_map(|k| vars.get(*k).cloned())
    };
    if let Some(v) = get(&["primary", "accent", "color-primary"]) {
        palette.primary = v;
    }
    if let Some(v) = get(&["on-primary", "accent-on"]) {
        palette.on_primary = v;
    }
    if let Some(v) = get(&["secondary", "color-secondary"]) {
        palette.secondary = v;
    }
    if let Some(v) = get(&["tertiary", "color-tertiary"]) {
        palette.tertiary = v;
    }
    if let Some(v) = get(&["background", "bg"]) {
        palette.background = v;
    }
    if let Some(v) = get(&["surface"]) {
        palette.surface = v;
    }
    if let Some(v) = get(&["surface-container"]) {
        palette.surface_container = v;
    }
    if let Some(v) = get(&["on-surface", "foreground"]) {
        palette.on_surface = v;
    }
    if let Some(v) = get(&["on-surface-variant", "muted"]) {
        palette.on_surface_variant = v;
    }
    if let Some(v) = get(&["outline-variant", "border"]) {
        palette.outline_variant = v;
    }
    palette
}
