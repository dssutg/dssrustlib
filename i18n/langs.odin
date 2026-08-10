// Package i18n contains routines for internationalization.
package i18n

// Lang identifies a language.
Lang :: enum {
	English,
	Russian,
}

// Predefined languages.

// plural_idx_by_lang returns the plural form index for the given count and
// language. English has two plural forms (0 - singular, 1 - plural), Russian
// has three (0 - one, 1 - few, 2 - many).
plural_idx_by_lang :: proc(lang: Lang, count: i64) -> int {
	switch lang {
	case .English:
		return plural_idx_english(count)
	case .Russian:
		return plural_idx_russian(count)
	}
	return 0
}
