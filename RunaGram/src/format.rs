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

fn month_name_ru(month: u32) -> &'static str {
    match month {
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

/// Format unix timestamp as `HH:MM`.
pub fn format_time(ts: i64) -> String {
    if ts <= 0 {
        return String::new();
    }
    let secs_in_day = ts.rem_euclid(86_400);
    let hour = secs_in_day / 3600;
    let minute = (secs_in_day % 3600) / 60;
    format!("{hour:02}:{minute:02}")
}

/// Day bucket (UTC day index) used to insert date separators between messages.
pub fn day_key(ts: i64) -> i64 {
    ts.div_euclid(86_400)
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
