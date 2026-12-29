//! Local Apple Color Emoji sprite-sheet loader (`emoji-datasource-apple` format).
//!
//! Looks for `sheet_apple_64.png` and `emoji.json` inside `%APPDATA%\RunaGram\emoji\`
//! (or `RunaGram/assets/emoji/`). Decodes the sprite sheet once on a background thread
//! and slices individual 64×64 RGBA tiles on demand — zero copyrighted assets in git.

use rune::{ImageLimits, Pixels, Waker, raster_rgba_contain};
use serde_json::Value;
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver};
use std::sync::Arc;

const TILE: usize = 64;
const CELL: usize = 66;
const PAD: usize = 1;

struct LoadedAtlas {
    sheet_w: usize,
    sheet_h: usize,
    rgba: Arc<Vec<u8>>,
    coords: HashMap<String, (u32, u32)>,
    categories: Vec<(&'static str, Vec<String>)>,
}

pub struct EmojiAtlas {
    rx: Option<Receiver<Option<LoadedAtlas>>>,
    loaded: Option<LoadedAtlas>,
    tiles: RefCell<HashMap<String, Pixels>>,
}

impl Default for EmojiAtlas {
    fn default() -> Self {
        Self::new()
    }
}

impl EmojiAtlas {
    pub fn new() -> Self {
        Self {
            rx: None,
            loaded: None,
            tiles: RefCell::new(HashMap::new()),
        }
    }

    /// Starts loading the emoji sprite sheet on a background thread if present.
    pub fn start_load(&mut self, waker: Waker) {
        if self.loaded.is_some() || self.rx.is_some() {
            return;
        }
        let Some(dir) = find_emoji_dir() else {
            return;
        };
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        std::thread::Builder::new()
            .name("runagram-emoji-atlas".into())
            .spawn(move || {
                let res = load_atlas_from_dir(&dir);
                let _ = tx.send(res);
                waker();
            })
            .ok();
    }

    /// Polls for background decode completion; returns `true` when atlas became ready.
    pub fn poll(&mut self) -> bool {
        let Some(rx) = &self.rx else {
            return false;
        };
        match rx.try_recv() {
            Ok(Some(atlas)) => {
                self.loaded = Some(atlas);
                self.rx = None;
                true
            }
            Ok(None) | Err(mpsc::TryRecvError::Disconnected) => {
                self.rx = None;
                false
            }
            Err(mpsc::TryRecvError::Empty) => false,
        }
    }

    /// Returns standard Telegram emoji categories loaded from `emoji.json`.
    pub fn categories(&self) -> &[(&'static str, Vec<String>)] {
        self.loaded
            .as_ref()
            .map_or(&[], |a| a.categories.as_slice())
    }

    /// Returns cached 64×64 RGBA `Pixels` for an emoji string (slicing lazily from the sheet).
    pub fn get(&self, emoji: &str) -> Option<Pixels> {
        let atlas = self.loaded.as_ref()?;
        let key = codepoints_key(emoji);
        if key.is_empty() {
            return None;
        }
        if let Some(px) = self.tiles.borrow().get(&key) {
            return Some(px.clone());
        }
        let stripped = key_without_vs16(&key);
        let &(sx, sy) = atlas
            .coords
            .get(&key)
            .or_else(|| atlas.coords.get(&stripped))
            .or_else(|| {
                let with_vs = format!("{stripped}-fe0f");
                atlas.coords.get(&with_vs)
            })?;
        let px = slice_tile(atlas, sx, sy)?;
        self.tiles.borrow_mut().insert(key, px.clone());
        Some(px)
    }
}

/// Ensures basic Unicode emoji that default to monochrome text presentation on Windows
/// receive Variation Selector 16 (`\u{FE0F}`) for color fallback rendering.
pub fn normalize_vs16(emoji: &str) -> String {
    let mut out = String::with_capacity(emoji.len() + 3);
    let chars: Vec<char> = emoji.chars().collect();
    for (i, &ch) in chars.iter().enumerate() {
        out.push(ch);
        let next = chars.get(i + 1).copied();
        if needs_vs16(ch) && !matches!(next, Some('\u{FE0F}' | '\u{FE0E}')) {
            out.push('\u{FE0F}');
        }
    }
    out
}

fn needs_vs16(ch: char) -> bool {
    matches!(
        ch,
        '\u{2764}' // ❤
            | '\u{263A}' // ☺
            | '\u{2639}' // ☹
            | '\u{270C}' // ✌
            | '\u{270A}'..='\u{270D}' // ✊✋✌✍
            | '\u{2714}' // ✔
            | '\u{2716}' // ✖
            | '\u{2600}' // ☀
            | '\u{2601}' // ☁
            | '\u{2614}' // ☔
            | '\u{2615}' // ☕
            | '\u{261D}' // ☝
            | '\u{2620}' // ☠
            | '\u{26A0}' // ⚠
            | '\u{26A1}' // ⚡
            | '\u{26BD}' // ⚽
            | '\u{2708}' // ✈
            | '\u{2709}' // ✉
            | '\u{2728}' // ✨
            | '\u{2744}' // ❄
            | '\u{2753}'..='\u{2757}' // ❓❔❕❗
            | '\u{2763}' // ❣
            | '\u{2B50}' // ⭐
            | '\u{2B55}' // ⭕
    )
}

fn codepoints_key(emoji: &str) -> String {
    emoji
        .chars()
        .filter(|&c| c != '\u{FE0E}')
        .map(|c| format!("{:04x}", c as u32))
        .collect::<Vec<_>>()
        .join("-")
}

fn key_without_vs16(key: &str) -> String {
    key.split('-')
        .filter(|&p| p != "fe0f")
        .collect::<Vec<_>>()
        .join("-")
}

fn slice_tile(atlas: &LoadedAtlas, sx: u32, sy: u32) -> Option<Pixels> {
    let ox = sx as usize * CELL + PAD;
    let oy = sy as usize * CELL + PAD;
    if ox + TILE > atlas.sheet_w || oy + TILE > atlas.sheet_h {
        return None;
    }
    let mut tile = Vec::with_capacity(TILE * TILE * 4);
    for row in 0..TILE {
        let start = ((oy + row) * atlas.sheet_w + ox) * 4;
        let end = start + TILE * 4;
        tile.extend_from_slice(&atlas.rgba[start..end]);
    }
    Some(Pixels::from_rgba(TILE as u32, TILE as u32, tile))
}

fn find_emoji_dir() -> Option<PathBuf> {
    let candidates = [
        crate::paths::user_data_root().join("emoji"),
        PathBuf::from("RunaGram/assets/emoji"),
        PathBuf::from("assets/emoji"),
    ];
    candidates.into_iter().find(|d| {
        d.join("sheet_apple_64.png").is_file() && d.join("emoji.json").is_file()
    })
}

fn load_atlas_from_dir(dir: &std::path::Path) -> Option<LoadedAtlas> {
    let json_bytes = std::fs::read(dir.join("emoji.json")).ok()?;
    let png_bytes = std::fs::read(dir.join("sheet_apple_64.png")).ok()?;
    let entries: Vec<Value> = serde_json::from_slice(&json_bytes).ok()?;
    let mut coords = HashMap::with_capacity(entries.len() * 2);
    let mut cat_buckets: [Vec<(u32, String)>; 8] = Default::default();
    for e in &entries {
        if !e
            .get("has_img_apple")
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
        {
            continue;
        }
        let Some(sx) = e.get("sheet_x").and_then(|v| v.as_u64()).map(|n| n as u32) else {
            continue;
        };
        let Some(sy) = e.get("sheet_y").and_then(|v| v.as_u64()).map(|n| n as u32) else {
            continue;
        };
        if let Some(u) = e.get("unified").and_then(|v| v.as_str()) {
            let k = u.to_ascii_lowercase();
            let stripped = key_without_vs16(&k);
            if let Some(cat) = e.get("category").and_then(|v| v.as_str())
                && let Some(idx) = category_index(cat)
                && let Some(glyph) = unified_to_string(u)
            {
                let order = e.get("sort_order").and_then(|v| v.as_u64()).unwrap_or(9999) as u32;
                cat_buckets[idx].push((order, glyph));
            }
            coords.insert(k, (sx, sy));
            coords.entry(stripped).or_insert((sx, sy));
        }
        if let Some(nq) = e.get("non_qualified").and_then(|v| v.as_str()) {
            coords
                .entry(nq.to_ascii_lowercase())
                .or_insert((sx, sy));
        }
        if let Some(vars) = e.get("skin_variations").and_then(|v| v.as_object()) {
            for v in vars.values() {
                if !v
                    .get("has_img_apple")
                    .and_then(|x| x.as_bool())
                    .unwrap_or(false)
                {
                    continue;
                }
                if let (Some(vsx), Some(vsy), Some(vu)) = (
                    v.get("sheet_x").and_then(|x| x.as_u64()).map(|n| n as u32),
                    v.get("sheet_y").and_then(|x| x.as_u64()).map(|n| n as u32),
                    v.get("unified").and_then(|x| x.as_str()),
                ) {
                    let k = vu.to_ascii_lowercase();
                    coords.insert(k.clone(), (vsx, vsy));
                    coords.entry(key_without_vs16(&k)).or_insert((vsx, vsy));
                }
            }
        }
    }
    const CAT_NAMES: [&str; 8] = [
        "Смайлы и люди",
        "Животные и природа",
        "Еда и напитки",
        "Занятия и спорт",
        "Путешествия и места",
        "Предметы",
        "Символы",
        "Флаги",
    ];
    let mut categories = Vec::with_capacity(8);
    for (idx, mut bucket) in cat_buckets.into_iter().enumerate() {
        bucket.sort_by_key(|&(ord, _)| ord);
        let list: Vec<String> = bucket.into_iter().map(|(_, g)| g).collect();
        if !list.is_empty() {
            categories.push((CAT_NAMES[idx], list));
        }
    }
    let limits = ImageLimits::new().with_max_side(4096);
    let (w, h, rgba) = raster_rgba_contain(&png_bytes, 4096, 4096, limits).ok()?;
    Some(LoadedAtlas {
        sheet_w: w as usize,
        sheet_h: h as usize,
        rgba: Arc::new(rgba),
        coords,
        categories,
    })
}

fn category_index(cat: &str) -> Option<usize> {
    match cat {
        "Smileys & Emotion" | "People & Body" => Some(0),
        "Animals & Nature" => Some(1),
        "Food & Drink" => Some(2),
        "Activities" => Some(3),
        "Travel & Places" => Some(4),
        "Objects" => Some(5),
        "Symbols" => Some(6),
        "Flags" => Some(7),
        _ => None,
    }
}

fn unified_to_string(unified: &str) -> Option<String> {
    let mut s = String::new();
    for hex in unified.split('-') {
        let code = u32::from_str_radix(hex, 16).ok()?;
        let ch = char::from_u32(code)?;
        s.push(ch);
    }
    Some(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_vs16_and_keys() {
        assert_eq!(normalize_vs16("❤"), "❤\u{FE0F}");
        assert_eq!(normalize_vs16("❤\u{FE0F}"), "❤\u{FE0F}");
        assert_eq!(codepoints_key("❤\u{FE0F}"), "2764-fe0f");
        assert_eq!(key_without_vs16("2764-fe0f"), "2764");
    }
}
