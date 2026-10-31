use crate::relative_date::RelDateLocale;

// EnglishDateLocale is the English localization of relative date phrases.
pub const EnglishDateLocale: RelDateLocale = RelDateLocale {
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

// plural_idx_english returns the plural form index for English:
// 0 for the singular form (count == 1) and 1 otherwise.
pub fn plural_idx_english(count: i64) -> usize {
    if count == 1 {
        0
    } else {
        1
    }
}

fn days_ago(days: i64) -> String {
    format!("{} days ago", days)
}

fn yesterday() -> String {
    "yesterday".to_string()
}

fn hours_ago(hours: i64) -> String {
    format!("{} hours ago", hours)
}

fn one_hour_ago() -> String {
    "1 hour ago".to_string()
}

fn minutes_ago(minutes: i64) -> String {
    format!("{} minutes ago", minutes)
}

fn one_minute_ago() -> String {
    "a minute ago".to_string()
}

fn seconds_ago(seconds: i64) -> String {
    format!("{} seconds ago", seconds)
}

fn just_then() -> String {
    "just then".to_string()
}

fn in_seconds(seconds: i64) -> String {
    format!("{} seconds", seconds)
}

fn in_one_minute() -> String {
    "in a minute".to_string()
}

fn in_minutes(minutes: i64) -> String {
    format!("in {} minutes", minutes)
}

fn in_one_hour() -> String {
    "in 1 hour".to_string()
}

fn in_hours(hours: i64) -> String {
    format!("in {} hours", hours)
}

fn tomorrow() -> String {
    "tomorrow".to_string()
}

fn in_days(days: i64) -> String {
    format!("in {} days", days)
}
