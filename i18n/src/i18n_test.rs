// Port of the original i18n test suite — package-internal tests.
use crate::english::*;
use crate::langs::*;
use crate::relative_date::*;
use crate::russian::*;

#[test]
fn test_plural_idx_english() {
    assert!(plural_idx_by_lang(Lang::English, 1) == 0, "singular");
    assert!(plural_idx_by_lang(Lang::English, 0) == 1, "plural for zero");
    assert!(plural_idx_by_lang(Lang::English, 2) == 1, "plural");
    assert!(plural_idx_by_lang(Lang::English, 21) == 1, "plural");
}

#[test]
fn test_plural_idx_russian() {
    assert!(plural_idx_by_lang(Lang::Russian, 1) == 0, "one");
    assert!(plural_idx_by_lang(Lang::Russian, 21) == 0, "one");
    assert!(plural_idx_by_lang(Lang::Russian, 2) == 1, "few");
    assert!(plural_idx_by_lang(Lang::Russian, 4) == 1, "few");
    assert!(plural_idx_by_lang(Lang::Russian, 22) == 1, "few");
    assert!(plural_idx_by_lang(Lang::Russian, 0) == 2, "many");
    assert!(plural_idx_by_lang(Lang::Russian, 5) == 2, "many");
    assert!(plural_idx_by_lang(Lang::Russian, 11) == 2, "many");
    assert!(plural_idx_by_lang(Lang::Russian, 14) == 2, "many");
}

#[test]
fn test_english_locale_phrases() {
    assert!(EnglishDateLocale.yesterday() == "yesterday", "yesterday");
    assert!(EnglishDateLocale.tomorrow() == "tomorrow", "tomorrow");
    assert!(EnglishDateLocale.just_then() == "just then", "just then");
    assert!(
        EnglishDateLocale.one_hour_ago() == "1 hour ago",
        "one hour ago"
    );
    assert!(
        EnglishDateLocale.one_minute_ago() == "a minute ago",
        "one minute ago"
    );
    assert!(EnglishDateLocale.days_ago(5) == "5 days ago", "days ago");
    assert!(EnglishDateLocale.hours_ago(3) == "3 hours ago", "hours ago");
    assert!(
        EnglishDateLocale.minutes_ago(2) == "2 minutes ago",
        "minutes ago"
    );
    assert!(
        EnglishDateLocale.seconds_ago(7) == "7 seconds ago",
        "seconds ago"
    );
    assert!(EnglishDateLocale.in_seconds(7) == "7 seconds", "in seconds");
    assert!(
        EnglishDateLocale.in_minutes(2) == "in 2 minutes",
        "in minutes"
    );
    assert!(EnglishDateLocale.in_hours(3) == "in 3 hours", "in hours");
    assert!(EnglishDateLocale.in_days(5) == "in 5 days", "in days");
    assert!(
        EnglishDateLocale.in_one_minute() == "in a minute",
        "in one minute"
    );
    assert!(
        EnglishDateLocale.in_one_hour() == "in 1 hour",
        "in one hour"
    );
}

#[test]
fn test_russian_locale_phrases() {
    assert!(RussianDateLocale.yesterday() == "вчера", "yesterday");
    assert!(RussianDateLocale.tomorrow() == "завтра", "tomorrow");
    assert!(RussianDateLocale.just_then() == "только что", "just then");
    assert!(RussianDateLocale.days_ago(1) == "1 день назад", "1 day ago");
    assert!(RussianDateLocale.days_ago(2) == "2 дня назад", "2 days ago");
    assert!(
        RussianDateLocale.days_ago(5) == "5 дней назад",
        "5 days ago"
    );
    assert!(
        RussianDateLocale.in_days(21) == "через 21 день",
        "in 21 days"
    );
    assert!(
        RussianDateLocale.in_days(22) == "через 22 дня",
        "in 22 days"
    );
    assert!(
        RussianDateLocale.in_days(25) == "через 25 дней",
        "in 25 days"
    );
    assert!(
        RussianDateLocale.hours_ago(11) == "11 часов назад",
        "11 hours ago"
    );
    assert!(
        RussianDateLocale.minutes_ago(3) == "3 минуты назад",
        "3 minutes ago"
    );
    assert!(
        RussianDateLocale.in_seconds(1) == "через 1 секунду",
        "in 1 second"
    );
}

#[test]
fn test_format_rel_date_english() {
    let now = Time::unix(1_700_000_000, 0);

    let past = Time::unix(1_700_000_000 - 45, 0);
    assert!(
        format_rel_date(past, now, EnglishDateLocale) == "45 seconds ago",
        "seconds ago"
    );

    let past = Time::unix(1_700_000_000 - 3 * 60, 0);
    assert!(
        format_rel_date(past, now, EnglishDateLocale) == "3 minutes ago",
        "minutes ago"
    );

    let past = Time::unix(1_700_000_000 - 2 * 3600, 0);
    assert!(
        format_rel_date(past, now, EnglishDateLocale) == "2 hours ago",
        "hours ago"
    );

    let past = Time::unix(1_700_000_000 - 86400, 0);
    assert!(
        format_rel_date(past, now, EnglishDateLocale) == "yesterday",
        "yesterday"
    );

    let past = Time::unix(1_700_000_000 - 5 * 86400, 0);
    assert!(
        format_rel_date(past, now, EnglishDateLocale) == "5 days ago",
        "days ago"
    );

    let past = Time::unix(1_700_000_000 - 10, 0);
    assert!(
        format_rel_date(past, now, EnglishDateLocale) == "just then",
        "just then"
    );
}

#[test]
fn test_format_rel_date_english_future() {
    let now = Time::unix(1_700_000_000, 0);

    let future = Time::unix(1_700_000_000 + 45, 0);
    assert!(
        format_rel_date(future, now, EnglishDateLocale) == "45 seconds",
        "in seconds"
    );

    let future = Time::unix(1_700_000_000 + 90, 0);
    assert!(
        format_rel_date(future, now, EnglishDateLocale) == "in a minute",
        "in a minute"
    );

    let future = Time::unix(1_700_000_000 + 86400, 0);
    assert!(
        format_rel_date(future, now, EnglishDateLocale) == "tomorrow",
        "tomorrow"
    );

    let future = Time::unix(1_700_000_000 + 2 * 86400, 0);
    assert!(
        format_rel_date(future, now, EnglishDateLocale) == "in 2 days",
        "in days"
    );

    let future = Time::unix(1_700_000_000 + 10, 0);
    assert!(
        format_rel_date(future, now, EnglishDateLocale) == "just then",
        "just then"
    );
}
