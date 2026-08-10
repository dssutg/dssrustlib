package i18n

import "core:fmt"

// EnglishDateLocale is the English localization of relative date phrases.
EnglishDateLocale := RelDateLocale {
	days_ago = proc(days: i64, allocator := context.allocator) -> string {
		return fmt.aprintf("%d days ago", days)
	},
	yesterday = proc() -> string {
		return "yesterday"
	},
	hours_ago = proc(hours: i64, allocator := context.allocator) -> string {
		return fmt.aprintf("%d hours ago", hours, allocator = allocator)
	},
	one_hour_ago = proc() -> string {
		return "1 hour ago"
	},
	minutes_ago = proc(minutes: i64, allocator := context.allocator) -> string {
		return fmt.aprintf("%d minutes ago", minutes, allocator = allocator)
	},
	one_minute_ago = proc() -> string {
		return "a minute ago"
	},
	seconds_ago = proc(seconds: i64, allocator := context.allocator) -> string {
		return fmt.aprintf("%d seconds ago", seconds, allocator = allocator)
	},
	just_then = proc() -> string {
		return "just then"
	},
	in_seconds = proc(seconds: i64, allocator := context.allocator) -> string {
		return fmt.aprintf("%d seconds", seconds, allocator = allocator)
	},
	in_one_minute = proc() -> string {
		return "in a minute"
	},
	in_minutes = proc(minutes: i64, allocator := context.allocator) -> string {
		return fmt.aprintf("in %d minutes", minutes, allocator = allocator)
	},
	in_one_hour = proc() -> string {
		return "in 1 hour"
	},
	in_hours = proc(hours: i64, allocator := context.allocator) -> string {
		return fmt.aprintf("in %d hours", hours, allocator = allocator)
	},
	tomorrow = proc() -> string {
		return "tomorrow"
	},
	in_days = proc(days: i64, allocator := context.allocator) -> string {
		return fmt.aprintf("in %d days", days, allocator = allocator)
	},
}

// plural_idx_english returns the plural form index for English:
// 0 for the singular form (count == 1) and 1 otherwise.
plural_idx_english :: proc(count: i64) -> int {
	if count != 1 {
		return 1
	}
	return 0
}
