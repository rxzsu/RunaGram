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
    if day == today - 1 {
        return "Вчера".to_string();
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
