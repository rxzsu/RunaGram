use std::time::{SystemTime, UNIX_EPOCH};

/// Howard Hinnant's civil-from-days algorithm (UTC).
/// Returns (year, month 1..=12, day 1..=31).
fn civil_from_days(days: i64) -> (i32, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if m <= 2 { y + 1 } else { y };
    (year as i32, m as u32, d as u32)
}

fn month_name_ru(month: u32) -> &'static str {    match month {
        1 => "января",
        2 => "февраля",
        3 => "марта",
        4 => "апреля",
        5 => "мая",
        6 => "июня",
        7 => "июля",
        8 => "августа",
        9 => "сентября",
        10 => "октября",
        11 => "ноября",
        12 => "декабря",
        _ => "",
    }
}

/// Local timezone offset from UTC in seconds (e.g. +10800 for UTC+3 / MSK).
fn local_offset_secs() -> i64 {
    #[cfg(windows)]
    {
        use std::sync::OnceLock;
        static OFFSET: OnceLock<i64> = OnceLock::new();
        *OFFSET.get_or_init(|| {
            #[repr(C)]
            struct SystemTimeWin {
                year: u16,
                month: u16,
                day_of_week: u16,
                day: u16,
                hour: u16,
                minute: u16,
                second: u16,
                milliseconds: u16,
            }
            #[repr(C)]
            struct TimeZoneInformation {
                bias: i32,
                standard_name: [u16; 32],
                standard_date: SystemTimeWin,
                standard_bias: i32,
                daylight_name: [u16; 32],
                daylight_date: SystemTimeWin,
                daylight_bias: i32,
            }
            #[link(name = "kernel32")]
            unsafe extern "system" {
                fn GetTimeZoneInformation(lp: *mut TimeZoneInformation) -> u32;
            }
            let mut tzi = unsafe { std::mem::zeroed::<TimeZoneInformation>() };
            let res = unsafe { GetTimeZoneInformation(&mut tzi) };
            // Win32: UTC = local + active_bias (minutes)
            let active_bias = match res {
                2 => tzi.bias + tzi.daylight_bias,
                1 => tzi.bias + tzi.standard_bias,
                _ => tzi.bias,
            };
            -(active_bias as i64) * 60
        })
    }
    #[cfg(not(windows))]
    {
        0
    }
}

/// Format unix timestamp as local `HH:MM`.
pub fn format_time(ts: i64) -> String {
    if ts <= 0 {
        return String::new();
    }
    let local = ts + local_offset_secs();
    let secs_in_day = local.rem_euclid(86_400);
    let hour = secs_in_day / 3600;
    let minute = (secs_in_day % 3600) / 60;
    format!("{hour:02}:{minute:02}")
}

/// Format unix timestamp as local `DD.MM.YYYY в HH:MM`.
pub fn format_date_time(ts: i64) -> String {
    if ts <= 0 {
        return String::new();
    }
    let local = ts + local_offset_secs();
    let (year, month, day) = civil_from_days(local.div_euclid(86_400));
    let secs_in_day = local.rem_euclid(86_400);
    let hour = secs_in_day / 3600;
    let minute = (secs_in_day % 3600) / 60;
    format!("{day:02}.{month:02}.{year} в {hour:02}:{minute:02}")
}

/// Day bucket (local day index) used to insert date separators between messages.
pub fn day_key(ts: i64) -> i64 {
    (ts + local_offset_secs()).div_euclid(86_400)
}

/// Format a day bucket as a human-readable Russian separator label.
pub fn format_date_label(ts: i64) -> String {
    if ts <= 0 {
        return String::new();
    }
    let now_secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(ts);
    let msg_day = day_key(ts);
    let today_day = day_key(now_secs);
    if msg_day == today_day {
        return "Сегодня".to_string();
    }
    if msg_day == today_day - 1 {
        return "Вчера".to_string();
    }
    let (year, month, day) = civil_from_days(msg_day);
    let (now_year, _, _) = civil_from_days(today_day);
    if year == now_year {
        format!("{day} {}", month_name_ru(month))
    } else {
        format!("{day} {} {year}", month_name_ru(month))
    }
}

fn month_short_ru(month: u32) -> &'static str {
    match month {
        1 => "янв",
        2 => "фев",
        3 => "мар",
        4 => "апр",
        5 => "мая",
        6 => "июн",
        7 => "июл",
        8 => "авг",
        9 => "сен",
        10 => "окт",
        11 => "ноя",
        12 => "дек",
        _ => "",
    }
}

/// Chat-list timestamp: `HH:MM` today, `Вчера`, short date this year, `DD.MM.YY` otherwise.
pub fn format_chat_time(ts: i64) -> String {
    if ts <= 0 {
        return String::new();
    }
    let now_secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(ts);
    let day = day_key(ts);
    let today = day_key(now_secs);
    if day == today {
        return format_time(ts);
    }
    if day >= today - 6 && day < today {
        // 1970-01-01 (day 0) was Thursday (3 in Mon=0..Sun=6).
        let wd = match (day + 3).rem_euclid(7) {
            0 => "Пн",
            1 => "Вт",
            2 => "Ср",
            3 => "Чт",
            4 => "Пт",
            5 => "Сб",
            _ => "Вс",
        };
        return wd.to_string();
    }
    let (year, month, d) = civil_from_days(day);
    let (now_year, _, _) = civil_from_days(today);
    if year == now_year {
        format!("{d} {}", month_short_ru(month))
    } else {
        format!("{d:02}.{month:02}.{year}")
    }
}

/// Format file size in human-readable Russian units.
pub fn format_size(bytes: i64) -> String {
    if bytes <= 0 {
        return String::new();
    }
    const KB: f64 = 1024.0;
    const MB: f64 = 1024.0 * 1024.0;
    const GB: f64 = 1024.0 * 1024.0 * 1024.0;
    let b = bytes as f64;
    if b < KB {
        format!("{bytes} Б")
    } else if b < MB {
        format!("{:.1} КБ", b / KB)
    } else if b < GB {
        format!("{:.1} МБ", b / MB)
    } else {
        format!("{:.2} ГБ", b / GB)
    }
}

/// `(prefix, country_code_len_in_digits, iso2, flag_emoji)` ordered longest-prefix-first
/// where prefixes overlap (e.g. `77`/`76` Kazakhstan before `7` Russia).
const PHONE_COUNTRIES: &[(&str, usize, &str, &str)] = &[
    // 3-digit codes (and overlapping prefixes)
    ("375", 3, "BY", "🇧🇾"), // Belarus
    ("380", 3, "UA", "🇺🇦"), // Ukraine
    ("370", 3, "LT", "🇱🇹"), // Lithuania
    ("371", 3, "LV", "🇱🇻"), // Latvia
    ("372", 3, "EE", "🇪🇪"), // Estonia
    ("373", 3, "MD", "🇲🇩"), // Moldova
    ("374", 3, "AM", "🇦🇲"), // Armenia
    ("381", 3, "RS", "🇷🇸"), // Serbia
    ("382", 3, "ME", "🇲🇪"), // Montenegro
    ("385", 3, "HR", "🇭🇷"), // Croatia
    ("386", 3, "SI", "🇸🇮"), // Slovenia
    ("387", 3, "BA", "🇧🇦"), // Bosnia & Herzegovina
    ("389", 3, "MK", "🇲🇰"), // North Macedonia
    ("351", 3, "PT", "🇵🇹"), // Portugal
    ("352", 3, "LU", "🇱🇺"), // Luxembourg
    ("353", 3, "IE", "🇮🇪"), // Ireland
    ("354", 3, "IS", "🇮🇸"), // Iceland
    ("358", 3, "FI", "🇫🇮"), // Finland
    ("359", 3, "BG", "🇧🇬"), // Bulgaria
    ("420", 3, "CZ", "🇨🇿"), // Czechia
    ("421", 3, "SK", "🇸🇰"), // Slovakia
    ("212", 3, "MA", "🇲🇦"), // Morocco
    ("213", 3, "DZ", "🇩🇿"), // Algeria
    ("216", 3, "TN", "🇹🇳"), // Tunisia
    ("234", 3, "NG", "🇳🇬"), // Nigeria
    ("254", 3, "KE", "🇰🇪"), // Kenya
    ("852", 3, "HK", "🇭🇰"), // Hong Kong
    ("855", 3, "KH", "🇰🇭"), // Cambodia
    ("880", 3, "BD", "🇧🇩"), // Bangladesh
    ("886", 3, "TW", "🇹🇼"), // Taiwan
    ("960", 3, "MV", "🇲🇻"), // Maldives
    ("961", 3, "LB", "🇱🇧"), // Lebanon
    ("962", 3, "JO", "🇯🇴"), // Jordan
    ("963", 3, "SY", "🇸🇾"), // Syria
    ("964", 3, "IQ", "🇮🇶"), // Iraq
    ("965", 3, "KW", "🇰🇼"), // Kuwait
    ("966", 3, "SA", "🇸🇦"), // Saudi Arabia
    ("968", 3, "OM", "🇴🇲"), // Oman
    ("970", 3, "PS", "🇵🇸"), // Palestine
    ("971", 3, "AE", "🇦🇪"), // UAE
    ("972", 3, "IL", "🇮🇱"), // Israel
    ("973", 3, "BH", "🇧🇭"), // Bahrain
    ("974", 3, "QA", "🇶🇦"), // Qatar
    ("975", 3, "BT", "🇧🇹"), // Bhutan
    ("976", 3, "MN", "🇲🇳"), // Mongolia
    ("977", 3, "NP", "🇳🇵"), // Nepal
    ("992", 3, "TJ", "🇹🇯"), // Tajikistan
    ("993", 3, "TM", "🇹🇲"), // Turkmenistan
    ("994", 3, "AZ", "🇦🇿"), // Azerbaijan
    ("995", 3, "GE", "🇬🇪"), // Georgia
    ("996", 3, "KG", "🇰🇬"), // Kyrgyzstan
    ("998", 3, "UZ", "🇺🇿"), // Uzbekistan
    // Kazakhstan shares +7 with Russia
    ("77", 1, "KZ", "🇰🇿"),
    ("76", 1, "KZ", "🇰🇿"),
    // 2-digit codes
    ("20", 2, "EG", "🇪🇬"), // Egypt
    ("27", 2, "ZA", "🇿🇦"), // South Africa
    ("30", 2, "GR", "🇬🇷"), // Greece
    ("31", 2, "NL", "🇳🇱"), // Netherlands
    ("32", 2, "BE", "🇧🇪"), // Belgium
    ("33", 2, "FR", "🇫🇷"), // France
    ("34", 2, "ES", "🇪🇸"), // Spain
    ("36", 2, "HU", "🇭🇺"), // Hungary
    ("39", 2, "IT", "🇮🇹"), // Italy
    ("40", 2, "RO", "🇷🇴"), // Romania
    ("41", 2, "CH", "🇨🇭"), // Switzerland
    ("43", 2, "AT", "🇦🇹"), // Austria
    ("44", 2, "GB", "🇬🇧"), // United Kingdom
    ("45", 2, "DK", "🇩🇰"), // Denmark
    ("46", 2, "SE", "🇸🇪"), // Sweden
    ("47", 2, "NO", "🇳🇴"), // Norway
    ("48", 2, "PL", "🇵🇱"), // Poland
    ("49", 2, "DE", "🇩🇪"), // Germany
    ("51", 2, "PE", "🇵🇪"), // Peru
    ("52", 2, "MX", "🇲🇽"), // Mexico
    ("53", 2, "CU", "🇨🇺"), // Cuba
    ("54", 2, "AR", "🇦🇷"), // Argentina
    ("55", 2, "BR", "🇧🇷"), // Brazil
    ("56", 2, "CL", "🇨🇱"), // Chile
    ("57", 2, "CO", "🇨🇴"), // Colombia
    ("58", 2, "VE", "🇻🇪"), // Venezuela
    ("60", 2, "MY", "🇲🇾"), // Malaysia
    ("61", 2, "AU", "🇦🇺"), // Australia
    ("62", 2, "ID", "🇮🇩"), // Indonesia
    ("63", 2, "PH", "🇵🇭"), // Philippines
    ("64", 2, "NZ", "🇳🇿"), // New Zealand
    ("65", 2, "SG", "🇸🇬"), // Singapore
    ("66", 2, "TH", "🇹🇭"), // Thailand
    ("81", 2, "JP", "🇯🇵"), // Japan
    ("82", 2, "KR", "🇰🇷"), // South Korea
    ("84", 2, "VN", "🇻🇳"), // Vietnam
    ("86", 2, "CN", "🇨🇳"), // China
    ("90", 2, "TR", "🇹🇷"), // Turkey
    ("91", 2, "IN", "🇮🇳"), // India
    ("92", 2, "PK", "🇵🇰"), // Pakistan
    ("93", 2, "AF", "🇦🇫"), // Afghanistan
    ("94", 2, "LK", "🇱🇰"), // Sri Lanka
    ("95", 2, "MM", "🇲🇲"), // Myanmar
    ("98", 2, "IR", "🇮🇷"), // Iran
    // 1-digit codes
    ("1", 1, "US", "🇺🇸"), // US / Canada
    ("7", 1, "RU", "🇷🇺"), // Russia
];

/// Return `(iso2, flag_emoji, country_code_len)` for a phone number string.
pub fn phone_country(raw: &str) -> (&'static str, &'static str, Option<usize>) {
    let digits: String = raw.chars().filter(|c| c.is_ascii_digit()).collect();
    if digits.is_empty() {
        return ("", "🌍", None);
    }
    for &(prefix, code_len, iso, flag) in PHONE_COUNTRIES {
        if digits.starts_with(prefix) {
            return (iso, flag, Some(code_len));
        }
    }
    ("", "🌍", None)
}

/// Format phone input as `+{code}-xxx-xxx-xx-xx` while mapping the byte cursor position.
pub fn format_phone_with_cursor(raw: &str, cursor_byte: usize) -> (String, usize) {
    let clamped = cursor_byte.min(raw.len());
    let mut digits_before = 0usize;
    let mut saw_plus_before = false;
    for (idx, ch) in raw.char_indices() {
        if idx >= clamped {
            break;
        }
        if ch.is_ascii_digit() {
            digits_before += 1;
        } else if ch == '+' && digits_before == 0 {
            saw_plus_before = true;
        }
    }

    let digits: String = raw
        .chars()
        .filter(|c| c.is_ascii_digit())
        .take(15)
        .collect();
    if digits.is_empty() {
        let out = if raw.contains('+') { "+" } else { "" }.to_string();
        let cur = if saw_plus_before && !out.is_empty() {
            1
        } else {
            0
        };
        return (out, cur);
    }

    let mut out = String::with_capacity(digits.len() + 6);
    out.push('+');
    let (_, _, code_len) = phone_country(&digits);
    let Some(code_len) = code_len else {
        out.push_str(&digits);
        let target_digits = digits_before.min(digits.len());
        let cur = if target_digits == 0 && !saw_plus_before {
            0
        } else {
            1 + target_digits
        };
        return (out, cur);
    };

    let split = code_len.min(digits.len());
    out.push_str(&digits[..split]);
    let rest = &digits[split..];
    if !rest.is_empty() {
        let mut pos = 0usize;
        let groups: &[usize] = &[3, 3, 2, 2, 2, 3];
        for &g in groups {
            if pos >= rest.len() {
                break;
            }
            out.push('-');
            let end = (pos + g).min(rest.len());
            out.push_str(&rest[pos..end]);
            pos = end;
        }
    }

    let target_digits = digits_before.min(digits.len());
    let mut seen_digits = 0usize;
    let mut new_cursor = out.len();
    if target_digits == 0 {
        new_cursor = usize::from(saw_plus_before);
    } else {
        for (idx, ch) in out.char_indices() {
            if ch.is_ascii_digit() {
                seen_digits += 1;
                if seen_digits == target_digits {
                    new_cursor = idx + ch.len_utf8();
                    break;
                }
            }
        }
    }
    (out, new_cursor)
}

/// Strip formatting characters from a phone number, keeping a leading `+` and digits.
pub fn normalize_phone(raw: &str) -> String {
    let digits: String = raw.chars().filter(|c| c.is_ascii_digit()).collect();
    if digits.is_empty() {
        String::new()
    } else {
        format!("+{digits}")
    }
}
