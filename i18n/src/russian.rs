use crate::langs::{plural_idx_by_lang, Lang};
use crate::relative_date::RelDateLocale;

// RussianDateLocale is the Russian localization of relative date phrases.
pub const RussianDateLocale: RelDateLocale = RelDateLocale {
    days_ago,
    yesterday,
    hours_ago,
    one_hour_ago,
    minutes_ago,
    one_minute_ago,
    seconds_ago,
    just_then,
    in_seconds,
    in_one_minute,
    in_minutes,
    in_one_hour,
    in_hours,
    tomorrow,
    in_days,
};

// plural_idx_russian returns the plural form index for Russian:
// 0 for one, 1 for few, 2 for many.
pub fn plural_idx_russian(count: i64) -> usize {
    if count % 10 == 1 && count % 100 != 11 {
        0 // 1 apple
    } else if count % 10 >= 2 && count % 10 <= 4 && (count % 100 < 10 || count % 100 >= 20) {
        1 // 2 apples
    } else {
        2 // 0 apples
    }
}

fn days_ago(days: i64) -> String {
    match plural_idx_by_lang(Lang::Russian, days) {
        0 => format!("{} день назад", days),
        1 => format!("{} дня назад", days),
        _ => format!("{} дней назад", days),
    }
}

fn yesterday() -> String {
    "вчера".to_string()
}

fn hours_ago(hours: i64) -> String {
    match plural_idx_by_lang(Lang::Russian, hours) {
        0 => format!("{} час назад", hours),
        1 => format!("{} часа назад", hours),
        _ => format!("{} часов назад", hours),
    }
}

fn one_hour_ago() -> String {
    "час назад".to_string()
}

fn minutes_ago(minutes: i64) -> String {
    match plural_idx_by_lang(Lang::Russian, minutes) {
        0 => format!("{} минута назад", minutes),
        1 => format!("{} минуты назад", minutes),
        _ => format!("{} минут назад", minutes),
    }
}

fn one_minute_ago() -> String {
    "одну минуту назад".to_string()
}

fn seconds_ago(seconds: i64) -> String {
    match plural_idx_by_lang(Lang::Russian, seconds) {
        0 => format!("{} секунда назад", seconds),
        1 => format!("{} секунды назад", seconds),
        _ => format!("{} секунд назад", seconds),
    }
}

fn just_then() -> String {
    "только что".to_string()
}

fn in_seconds(seconds: i64) -> String {
    match plural_idx_by_lang(Lang::Russian, seconds) {
        0 => format!("через {} секунду", seconds),
        1 => format!("через {} секунды", seconds),
        _ => format!("через {} секунд", seconds),
    }
}

fn in_one_minute() -> String {
    "через минуту".to_string()
}

fn in_minutes(minutes: i64) -> String {
    match plural_idx_by_lang(Lang::Russian, minutes) {
        0 => format!("через {} минуту", minutes),
        1 => format!("через {} минуты", minutes),
        _ => format!("через {} минут", minutes),
    }
}

fn in_one_hour() -> String {
    "через час".to_string()
}

fn in_hours(hours: i64) -> String {
    match plural_idx_by_lang(Lang::Russian, hours) {
        0 => format!("через {} час", hours),
        1 => format!("через {} часа", hours),
        _ => format!("через {} часов", hours),
    }
}

fn tomorrow() -> String {
    "завтра".to_string()
}

fn in_days(days: i64) -> String {
    match plural_idx_by_lang(Lang::Russian, days) {
        0 => format!("через {} день", days),
        1 => format!("через {} дня", days),
        _ => format!("через {} дней", days),
    }
}
