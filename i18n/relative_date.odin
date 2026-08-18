package i18n

import "core:time"

// RelDateLocale describes the localization of the relative date phrases.
// It is implemented per language as a set of procedure fields.
RelDateLocale :: struct {
	days_ago:       proc(days: i64, allocator := context.allocator) -> string,
	yesterday:      proc() -> string,
	hours_ago:      proc(hours: i64, allocator := context.allocator) -> string,
	one_hour_ago:   proc() -> string,
	minutes_ago:    proc(minutes: i64, allocator := context.allocator) -> string,
	one_minute_ago: proc() -> string,
	seconds_ago:    proc(seconds: i64, allocator := context.allocator) -> string,
	just_then:      proc() -> string,
	in_seconds:     proc(seconds: i64, allocator := context.allocator) -> string,
	in_one_minute:  proc() -> string,
	in_minutes:     proc(minutes: i64, allocator := context.allocator) -> string,
	in_one_hour:    proc() -> string,
	in_hours:       proc(hours: i64, allocator := context.allocator) -> string,
	tomorrow:       proc() -> string,
	in_days:        proc(days: i64, allocator := context.allocator) -> string,
}

Minute_Secs :: i64(60)
Hour_Secs :: i64(60 * 60)
Day_Secs :: i64(60 * 60 * 24)

// format_rel_date formats a relative date. Relative dates are the ones that
// are relative to today. For example, if today is May 10, then May 9 is
// formatted as simply Yesterday.
format_rel_date :: proc(some_time, now: time.Time, date_locale: RelDateLocale) -> string {
	now_unix := time.time_to_unix(now)
	some_time_unix := time.time_to_unix(some_time)

	delta := now_unix - some_time_unix

	if delta < 0 {
		abs_delta := abs(delta)

		switch {
		case abs_delta < 30:
			return date_locale.just_then()
		case abs_delta < Minute_Secs:
			return date_locale.in_seconds(abs_delta)
		case abs_delta < 2 * Minute_Secs:
			return date_locale.in_one_minute()
		case abs_delta < Hour_Secs:
			return date_locale.in_minutes(abs_delta / Minute_Secs)
		case abs_delta / Hour_Secs == 1:
			return date_locale.in_one_hour()
		case abs_delta < Day_Secs:
			return date_locale.in_hours(abs_delta / Hour_Secs)
		case abs_delta < 2 * Day_Secs:
			return date_locale.tomorrow()
		case:
			return date_locale.in_days(abs_delta / Day_Secs)
		}
	}

	switch {
	case delta < 30:
		return date_locale.just_then()
	case delta < Minute_Secs:
		return date_locale.seconds_ago(delta)
	case delta < 2 * Minute_Secs:
		return date_locale.one_minute_ago()
	case delta < Hour_Secs:
		return date_locale.minutes_ago(delta / Minute_Secs)
	case delta / Hour_Secs == 1:
		return date_locale.one_hour_ago()
	case delta < Day_Secs:
		return date_locale.hours_ago(delta / Hour_Secs)
	case delta < 2 * Day_Secs:
		return date_locale.yesterday()
	case:
		return date_locale.days_ago(delta / Day_Secs)
	}
}
