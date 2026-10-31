use crate::english::plural_idx_english;
use crate::russian::plural_idx_russian;

// Lang identifies a language.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    English,
    Russian,
}

// Predefined languages.

// plural_idx_by_lang returns the plural form index for the given count and
// language. English has two plural forms (0 - singular, 1 - plural), Russian
// has three (0 - one, 1 - few, 2 - many).
pub fn plural_idx_by_lang(lang: Lang, count: i64) -> usize {
    match lang {
        Lang::English => plural_idx_english(count),
        Lang::Russian => plural_idx_russian(count),
    }
}
