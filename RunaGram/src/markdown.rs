//! Lightweight Markdown <-> TDLib `formattedText` (UTF-16 entities) <-> Rune `Span` helpers.

use crate::tdlib::{EntityKind, TextEntity};
use rune::{Color, Link, Span};
use serde_json::{Value, json};
use std::collections::HashSet;

/// Converts a UTF-16 code unit offset in `s` to a valid UTF-8 byte offset.
pub fn utf16_to_utf8_offset(s: &str, utf16_offset: usize) -> usize {
    let mut u16_pos = 0usize;
    for (byte_idx, ch) in s.char_indices() {
        if u16_pos >= utf16_offset {
            return byte_idx;
        }
        u16_pos += ch.len_utf16();
    }
    s.len()
}

/// Converts TDLib `TextEntity` list (UTF-16 offsets) to a display string (replacing unrevealed
/// spoilers with a twinkling dotted mask so text is unreadable until clicked),
/// Rune `Vec<Span>`, and interactive `Vec<Link>` (clickable URLs + click-to-reveal spoilers).
pub fn entities_to_rich(
    msg_id: i64,
    text: &str,
    entities: &[TextEntity],
    accent: Color,
    base_fg: Color,
    revealed_spoilers: &HashSet<(i64, usize)>,
    spoiler_frame: u8,
) -> (String, Vec<Span>, Vec<Link>) {
    // 1. Collect unrevealed spoiler UTF-8 byte ranges (non-overlapping, sorted).
    let mut masked_ranges: Vec<(usize, usize)> = entities
        .iter()
        .filter(|e| {
            matches!(e.kind, EntityKind::Spoiler)
                && e.length > 0
                && !revealed_spoilers.contains(&(msg_id, e.offset))
        })
        .filter_map(|e| {
            let s = utf16_to_utf8_offset(text, e.offset);
            let en = utf16_to_utf8_offset(text, e.offset + e.length);
            (en > s).then_some((s, en))
        })
        .collect();
    masked_ranges.sort_by_key(|r| r.0);

    // 2. Build display string substituting unrevealed spoiler characters with a subtle dotted
    //    pattern, tracking exact old->new byte offset mapping for all spans/links.
    let mut display = String::with_capacity(text.len());
    let mut byte_map = vec![0usize; text.len() + 1];
    let mut m_idx = 0usize;
    for (bi, ch) in text.char_indices() {
        byte_map[bi] = display.len();
        while m_idx < masked_ranges.len() && bi >= masked_ranges[m_idx].1 {
            m_idx += 1;
        }
        let in_mask = m_idx < masked_ranges.len()
            && bi >= masked_ranges[m_idx].0
            && bi < masked_ranges[m_idx].1;
        if in_mask {
            let repl = if ch.is_whitespace() { ' ' } else { '∙' };
            display.push(repl);
        } else {
            display.push(ch);
        }
    }
    byte_map[text.len()] = display.len();

    let mut spans = Vec::with_capacity(entities.len());
    let mut links = Vec::new();
    for ent in entities {
        if ent.length == 0 {
            continue;
        }
        let raw_start = utf16_to_utf8_offset(text, ent.offset);
        let raw_end = utf16_to_utf8_offset(text, ent.offset + ent.length);
        if raw_end <= raw_start {
            continue;
        }
        let start = byte_map[raw_start];
        let end = byte_map[raw_end];
        let mut sp = Span::new(start, end);
        match &ent.kind {
            EntityKind::Bold => {
                sp.weight = Some(600.0);
            }
            EntityKind::Italic => {
                sp.italic = true;
            }
            EntityKind::Underline => {
                sp.underline = Some(base_fg);
            }
            EntityKind::Strikethrough => {
                sp.color = Some(base_fg.alpha(0.55));
            }
            EntityKind::Spoiler => {
                if revealed_spoilers.contains(&(msg_id, ent.offset)) {
                    sp.bg = Some(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x14));
                    sp.bg_pad = 2.0;
                } else {
                    sp.bg = Some(Color::srgba_u8(0x8A, 0x98, 0xB2, 0x38));
                    sp.bg_pad = 2.5;
                    let shimmer = match spoiler_frame % 6 {
                        0 => 0x48,
                        1 => 0x7A,
                        2 => 0xBA,
                        3 => 0xE6,
                        4 => 0xA8,
                        _ => 0x62,
                    };
                    sp.color = Some(Color::srgba_u8(0xFF, 0xFF, 0xFF, shimmer));
                    links.push(Link::new(start..end, format!("spoiler:{msg_id}:{}", ent.offset)));
                }
            }
            EntityKind::Code | EntityKind::Pre => {
                sp.mono = true;
                sp.bg = Some(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x16));
                sp.bg_pad = 2.5;
            }
            EntityKind::Url => {
                let raw = &text[raw_start..raw_end];
                let url = if raw.starts_with("http://") || raw.starts_with("https://") {
                    raw.to_string()
                } else {
                    format!("https://{raw}")
                };
                sp.color = Some(accent);
                sp.underline = Some(accent.alpha(0.75));
                links.push(Link::new(start..end, format!("url:{url}")).href(&url));
            }
            EntityKind::TextUrl(url) => {
                let normalized = if url.starts_with("http://") || url.starts_with("https://") || url.starts_with("mailto:") {
                    url.clone()
                } else {
                    format!("https://{url}")
                };
                sp.color = Some(accent);
                sp.underline = Some(accent.alpha(0.75));
                links.push(Link::new(start..end, format!("url:{normalized}")).href(&normalized));
            }
            EntityKind::Mention => {
                sp.color = Some(accent);
                sp.underline = Some(accent.alpha(0.55));
                let raw = &text[raw_start..raw_end];
                let clean = raw.trim_start_matches('@');
                links.push(
                    Link::new(start..end, format!("mention:{clean}"))
                        .href(format!("https://t.me/{clean}")),
                );
            }
            EntityKind::MentionName(uid) => {
                sp.color = Some(accent);
                sp.underline = Some(accent.alpha(0.55));
                links.push(
                    Link::new(start..end, format!("user:{uid}"))
                        .href(format!("tg://user?id={uid}")),
                );
            }
            EntityKind::Hashtag => {
                sp.color = Some(accent);
                let tag = &text[start..end];
                links.push(Link::new(start..end, format!("hashtag:{tag}")));
            }
            EntityKind::BlockQuote | EntityKind::ExpandableBlockQuote => {
                sp.color = Some(base_fg.alpha(0.95));
            }
            EntityKind::CustomEmoji(_) => {
                sp.color = Some(accent);
            }
        }
        spans.push(sp);
    }
    (display, spans, links)
}

/// Parses lightweight Markdown (`**bold**`, `__italic__`, `~~strike~~`, `||spoiler||`,
/// `` `code` ``, ```` ```pre``` ````, `[text](url)`) into plain text + UTF-16 `TextEntity` list.
pub fn parse_markdown(input: &str) -> (String, Vec<TextEntity>) {
    let mut out = String::with_capacity(input.len());
    let mut entities = Vec::new();
    let mut u16_len = 0usize;
    let bytes = input.as_bytes();
    let mut i = 0usize;

    let push_str = |out: &mut String, u16_len: &mut usize, s: &str| {
        out.push_str(s);
        *u16_len += s.encode_utf16().count();
    };

    while i < bytes.len() {
        // Code block: ```...```
        if input[i..].starts_with("```")
            && let Some(end_rel) = input[i + 3..].find("```")
        {
            let inner = &input[i + 3..i + 3 + end_rel];
            let inner = inner.strip_prefix('\n').unwrap_or(inner);
            let start = u16_len;
            push_str(&mut out, &mut u16_len, inner);
            if u16_len > start {
                entities.push(TextEntity {
                    offset: start,
                    length: u16_len - start,
                    kind: EntityKind::Pre,
                });
            }
            i += 6 + end_rel;
            continue;
        }
        // Inline code: `...`
        if bytes[i] == b'`'
            && let Some(end_rel) = input[i + 1..].find('`')
            && end_rel > 0
        {
            let inner = &input[i + 1..i + 1 + end_rel];
            let start = u16_len;
            push_str(&mut out, &mut u16_len, inner);
            entities.push(TextEntity {
                offset: start,
                length: u16_len - start,
                kind: EntityKind::Code,
            });
            i += 2 + end_rel;
            continue;
        }
        // Link: [label](url)
        if bytes[i] == b'['
            && let Some(mid_rel) = input[i + 1..].find("](")
            && let Some(end_rel) = input[i + 1 + mid_rel + 2..].find(')')
        {
            let label = &input[i + 1..i + 1 + mid_rel];
            let url = &input[i + 1 + mid_rel + 2..i + 1 + mid_rel + 2 + end_rel];
            if !label.is_empty() && !url.is_empty() && (url.starts_with("http://") || url.starts_with("https://") || url.starts_with("tg://")) {
                let start = u16_len;
                push_str(&mut out, &mut u16_len, label);
                entities.push(TextEntity {
                    offset: start,
                    length: u16_len - start,
                    kind: EntityKind::TextUrl(url.to_string()),
                });
                i += 1 + mid_rel + 2 + end_rel + 1;
                continue;
            }
        }
        // Delimited styles: **bold**, __italic__, ~~strike~~, ||spoiler||
        let delim = if input[i..].starts_with("**") {
            Some(("**", EntityKind::Bold))
        } else if input[i..].starts_with("__") {
            Some(("__", EntityKind::Italic))
        } else if input[i..].starts_with("~~") {
            Some(("~~", EntityKind::Strikethrough))
        } else if input[i..].starts_with("||") {
            Some(("||", EntityKind::Spoiler))
        } else {
            None
        };
        if let Some((tag, kind)) = delim
            && let Some(end_rel) = input[i + tag.len()..].find(tag)
            && end_rel > 0
        {
            let inner = &input[i + tag.len()..i + tag.len() + end_rel];
            let start = u16_len;
            push_str(&mut out, &mut u16_len, inner);
            entities.push(TextEntity {
                offset: start,
                length: u16_len - start,
                kind,
            });
            i += tag.len() * 2 + end_rel;
            continue;
        }

        // Plain character
        let ch = input[i..].chars().next().unwrap();
        out.push(ch);
        u16_len += ch.len_utf16();
        i += ch.len_utf8();
    }

    (out, entities)
}

/// Serializes `TextEntity` slice to TDLib `vector<textEntity>` JSON (`td_api.tl:114`).
pub fn entities_to_td_json(entities: &[TextEntity]) -> Value {
    let arr: Vec<Value> = entities
        .iter()
        .map(|e| {
            let ty = match &e.kind {
                EntityKind::Bold => json!({ "@type": "textEntityTypeBold" }),
                EntityKind::Italic => json!({ "@type": "textEntityTypeItalic" }),
                EntityKind::Underline => json!({ "@type": "textEntityTypeUnderline" }),
                EntityKind::Strikethrough => json!({ "@type": "textEntityTypeStrikethrough" }),
                EntityKind::Spoiler => json!({ "@type": "textEntityTypeSpoiler" }),
                EntityKind::Code => json!({ "@type": "textEntityTypeCode" }),
                EntityKind::Pre => json!({ "@type": "textEntityTypePre" }),
                EntityKind::Url => json!({ "@type": "textEntityTypeUrl" }),
                EntityKind::TextUrl(url) => json!({ "@type": "textEntityTypeTextUrl", "url": url }),
                EntityKind::Mention => json!({ "@type": "textEntityTypeMention" }),
                EntityKind::MentionName(uid) => json!({
                    "@type": "textEntityTypeMentionName",
                    "user_id": uid
                }),
                EntityKind::Hashtag => json!({ "@type": "textEntityTypeHashtag" }),
                EntityKind::BlockQuote => json!({ "@type": "textEntityTypeBlockQuote" }),
                EntityKind::ExpandableBlockQuote => {
                    json!({ "@type": "textEntityTypeExpandableBlockQuote" })
                }
                EntityKind::CustomEmoji(id) => {
                    json!({ "@type": "textEntityTypeCustomEmoji", "custom_emoji_id": id.to_string() })
                }
            };
            json!({
                "@type": "textEntity",
                "offset": e.offset,
                "length": e.length,
                "type": ty
            })
        })
        .collect();
        Value::Array(arr)
}

/// Detects programming language from a code snippet for header badge & syntax highlighting.
pub fn detect_code_language(code: &str) -> &'static str {
    let c = code.trim();
    if c.contains("fn main")
        || c.contains("println!(")
        || c.contains("let mut ")
        || c.contains("impl ")
        || c.contains("pub fn ")
        || c.contains("match ") && c.contains("=>")
    {
        "rust"
    } else if c.contains("def ") && c.contains(':')
        || c.contains("import ") && !c.contains(" from '") && !c.contains(" from \"")
        || c.contains("print(") && !c.contains(';')
    {
        "python"
    } else if c.contains("interface ") && c.contains(':') || c.contains(": string") || c.contains(": number") {
        "typescript"
    } else if c.contains("console.log(") || c.contains("const ") || c.contains("function ") || c.contains("=> {") {
        "javascript"
    } else if c.contains("package ") && c.contains("func ") {
        "go"
    } else if c.contains("#include") || c.contains("std::cout") || c.contains("printf(") {
        "cpp"
    } else if c.contains("SELECT ") || c.contains("select ") || c.contains("INSERT INTO") || c.contains("CREATE TABLE") {
        "sql"
    } else if (c.starts_with('{') && c.ends_with('}')) || (c.starts_with('[') && c.ends_with(']')) {
        "json"
    } else if c.starts_with("#!/") || c.contains("cargo ") || c.contains("git ") || c.contains("npm ") {
        "bash"
    } else if c.contains("<div") || c.contains("<html") || c.contains("</") {
        "html"
    } else {
        "code"
    }
}

/// Lightweight token highlighter returning Rune `Span` colors for code blocks.
pub fn highlight_code_spans(code: &str, lang: &str) -> Vec<Span> {
    let kw_color = Color::srgb_u8(0xD5, 0x9E, 0xF5); // purple
    let str_color = Color::srgb_u8(0x88, 0xDC, 0x9B); // green
    let fn_color = Color::srgb_u8(0xFF, 0xB8, 0x6C); // orange
    let macro_color = Color::srgb_u8(0xF5, 0xD7, 0x7A); // yellow
    let num_color = Color::srgb_u8(0x74, 0xD0, 0xFF); // cyan
    let cmt_color = Color::srgb_u8(0x9A, 0xA6, 0xB8); // muted gray

    let keywords: &[&str] = match lang {
        "rust" => &[
            "fn", "let", "mut", "pub", "struct", "enum", "impl", "trait", "for", "while",
            "loop", "if", "else", "match", "return", "use", "mod", "async", "await", "where",
            "const", "static", "self", "Self", "true", "false", "Some", "None", "Ok", "Err",
        ],
        "python" => &[
            "def", "class", "import", "from", "return", "if", "elif", "else", "for", "while",
            "in", "and", "or", "not", "True", "False", "None", "async", "await", "with", "as",
        ],
        "javascript" | "typescript" => &[
            "function", "const", "let", "var", "return", "if", "else", "for", "while", "class",
            "import", "export", "from", "async", "await", "true", "false", "null", "interface",
            "type", "new",
        ],
        "go" => &[
            "package", "import", "func", "var", "const", "type", "struct", "return", "if",
            "else", "for", "range", "go", "defer", "true", "false", "nil",
        ],
        "sql" => &[
            "SELECT", "FROM", "WHERE", "INSERT", "INTO", "VALUES", "UPDATE", "SET", "DELETE",
            "CREATE", "TABLE", "JOIN", "ON", "AND", "OR", "ORDER", "BY", "LIMIT",
        ],
        _ => &["fn", "let", "if", "else", "return", "for", "while", "true", "false"],
    };

    let bytes = code.as_bytes();
    let mut spans = Vec::new();
    let mut i = 0usize;
    while i < bytes.len() {
        // Line comment // or #
        if (bytes[i] == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'/')
            || (bytes[i] == b'#' && matches!(lang, "python" | "bash"))
        {
            let start = i;
            while i < bytes.len() && bytes[i] != b'\n' {
                i += 1;
            }
            let mut sp = Span::new(start, i);
            sp.color = Some(cmt_color);
            sp.italic = true;
            spans.push(sp);
            continue;
        }
        // String literal "..." or '...'
        if bytes[i] == b'"' || bytes[i] == b'\'' {
            let quote = bytes[i];
            let start = i;
            i += 1;
            while i < bytes.len() {
                if bytes[i] == b'\\' && i + 1 < bytes.len() {
                    i += 2;
                    continue;
                }
                if bytes[i] == quote {
                    i += 1;
                    break;
                }
                i += 1;
            }
            let mut sp = Span::new(start, i);
            sp.color = Some(str_color);
            spans.push(sp);
            continue;
        }
        // Number literal
        if bytes[i].is_ascii_digit() {
            let start = i;
            while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'.' || bytes[i] == b'_') {
                i += 1;
            }
            let mut sp = Span::new(start, i);
            sp.color = Some(num_color);
            spans.push(sp);
            continue;
        }
        // Identifier / keyword / macro / function call
        if bytes[i].is_ascii_alphabetic() || bytes[i] == b'_' {
            let start = i;
            while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            let word = &code[start..i];
            if keywords.contains(&word) {
                let mut sp = Span::new(start, i);
                sp.color = Some(kw_color);
                sp.weight = Some(600.0);
                spans.push(sp);
            } else if i < bytes.len() && bytes[i] == b'!' {
                let mut sp = Span::new(start, i + 1);
                sp.color = Some(macro_color);
                spans.push(sp);
                i += 1;
                continue;
            } else if i < bytes.len() && bytes[i] == b'(' {
                let mut sp = Span::new(start, i);
                sp.color = Some(fn_color);
                sp.weight = Some(600.0);
                spans.push(sp);
            }
            continue;
        }
        i += 1;
    }
    spans
}
