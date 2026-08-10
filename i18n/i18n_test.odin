package i18n

import "core:testing"
import "core:time"

@(test)
test_plural_idx_english :: proc(t: ^testing.T) {
	testing.expect(t, plural_idx_by_lang(.English, 1) == 0, "singular")
	testing.expect(t, plural_idx_by_lang(.English, 0) == 1, "plural for zero")
	testing.expect(t, plural_idx_by_lang(.English, 2) == 1, "plural")
	testing.expect(t, plural_idx_by_lang(.English, 21) == 1, "plural")
}

@(test)
test_plural_idx_russian :: proc(t: ^testing.T) {
	testing.expect(t, plural_idx_by_lang(.Russian, 1) == 0, "one")
	testing.expect(t, plural_idx_by_lang(.Russian, 21) == 0, "one")
	testing.expect(t, plural_idx_by_lang(.Russian, 2) == 1, "few")
	testing.expect(t, plural_idx_by_lang(.Russian, 4) == 1, "few")
	testing.expect(t, plural_idx_by_lang(.Russian, 22) == 1, "few")
	testing.expect(t, plural_idx_by_lang(.Russian, 0) == 2, "many")
	testing.expect(t, plural_idx_by_lang(.Russian, 5) == 2, "many")
	testing.expect(t, plural_idx_by_lang(.Russian, 11) == 2, "many")
	testing.expect(t, plural_idx_by_lang(.Russian, 14) == 2, "many")
}

@(test)
test_english_locale_phrases :: proc(t: ^testing.T) {
	testing.expect(t, EnglishDateLocale.yesterday() == "yesterday", "yesterday")
	testing.expect(t, EnglishDateLocale.tomorrow() == "tomorrow", "tomorrow")
	testing.expect(t, EnglishDateLocale.just_then() == "just then", "just then")
	testing.expect(t, EnglishDateLocale.one_hour_ago() == "1 hour ago", "one hour ago")
	testing.expect(t, EnglishDateLocale.one_minute_ago() == "a minute ago", "one minute ago")
	testing.expect(t, EnglishDateLocale.days_ago(5) == "5 days ago", "days ago")
	testing.expect(t, EnglishDateLocale.hours_ago(3) == "3 hours ago", "hours ago")
	testing.expect(t, EnglishDateLocale.minutes_ago(2) == "2 minutes ago", "minutes ago")
	testing.expect(t, EnglishDateLocale.seconds_ago(7) == "7 seconds ago", "seconds ago")
	testing.expect(t, EnglishDateLocale.in_seconds(7) == "7 seconds", "in seconds")
	testing.expect(t, EnglishDateLocale.in_minutes(2) == "in 2 minutes", "in minutes")
	testing.expect(t, EnglishDateLocale.in_hours(3) == "in 3 hours", "in hours")
	testing.expect(t, EnglishDateLocale.in_days(5) == "in 5 days", "in days")
	testing.expect(t, EnglishDateLocale.in_one_minute() == "in a minute", "in one minute")
	testing.expect(t, EnglishDateLocale.in_one_hour() == "in 1 hour", "in one hour")
}

@(test)
test_russian_locale_phrases :: proc(t: ^testing.T) {
	testing.expect(t, RussianDateLocale.yesterday() == "вчера", "yesterday")
	testing.expect(t, RussianDateLocale.tomorrow() == "завтра", "tomorrow")
	testing.expect(t, RussianDateLocale.just_then() == "только что", "just then")
	testing.expect(t, RussianDateLocale.days_ago(1) == "1 день назад", "1 day ago")
	testing.expect(t, RussianDateLocale.days_ago(2) == "2 дня назад", "2 days ago")
	testing.expect(t, RussianDateLocale.days_ago(5) == "5 дней назад", "5 days ago")
	testing.expect(t, RussianDateLocale.in_days(21) == "через 21 день", "in 21 days")
	testing.expect(t, RussianDateLocale.in_days(22) == "через 22 дня", "in 22 days")
	testing.expect(t, RussianDateLocale.in_days(25) == "через 25 дней", "in 25 days")
	testing.expect(
		t,
		RussianDateLocale.hours_ago(11) == "11 часов назад",
		"11 hours ago",
	)
	testing.expect(
		t,
		RussianDateLocale.minutes_ago(3) == "3 минуты назад",
		"3 minutes ago",
	)
	testing.expect(
		t,
		RussianDateLocale.in_seconds(1) == "через 1 секунду",
		"in 1 second",
	)
}

@(test)
test_format_rel_date_english :: proc(t: ^testing.T) {
	now := time.unix(1_700_000_000, 0)

	past := time.unix(1_700_000_000 - 45, 0)
	testing.expect(
		t,
		format_rel_date(past, now, EnglishDateLocale) == "45 seconds ago",
		"seconds ago",
	)

	past = time.unix(1_700_000_000 - 3 * 60, 0)
	testing.expect(
		t,
		format_rel_date(past, now, EnglishDateLocale) == "3 minutes ago",
		"minutes ago",
	)

	past = time.unix(1_700_000_000 - 2 * 3600, 0)
	testing.expect(t, format_rel_date(past, now, EnglishDateLocale) == "2 hours ago", "hours ago")

	past = time.unix(1_700_000_000 - 86400, 0)
	testing.expect(t, format_rel_date(past, now, EnglishDateLocale) == "yesterday", "yesterday")

	past = time.unix(1_700_000_000 - 5 * 86400, 0)
	testing.expect(t, format_rel_date(past, now, EnglishDateLocale) == "5 days ago", "days ago")

	past = time.unix(1_700_000_000 - 10, 0)
	testing.expect(t, format_rel_date(past, now, EnglishDateLocale) == "just then", "just then")
}

@(test)
test_format_rel_date_english_future :: proc(t: ^testing.T) {
	now := time.unix(1_700_000_000, 0)

	future := time.unix(1_700_000_000 + 45, 0)
	testing.expect(
		t,
		format_rel_date(future, now, EnglishDateLocale) == "45 seconds",
		"in seconds",
	)

	future = time.unix(1_700_000_000 + 90, 0)
	testing.expect(
		t,
		format_rel_date(future, now, EnglishDateLocale) == "in a minute",
		"in a minute",
	)

	future = time.unix(1_700_000_000 + 86400, 0)
	testing.expect(t, format_rel_date(future, now, EnglishDateLocale) == "tomorrow", "tomorrow")

	future = time.unix(1_700_000_000 + 2 * 86400, 0)
	testing.expect(t, format_rel_date(future, now, EnglishDateLocale) == "in 2 days", "in days")

	future = time.unix(1_700_000_000 + 10, 0)
	testing.expect(t, format_rel_date(future, now, EnglishDateLocale) == "just then", "just then")
}
