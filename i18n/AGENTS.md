# AGENTS.md

## What this is

Internationalization basics under `package i18n`: plural-form dispatch and relative date formatting, currently for English and Russian. To add a language you implement a `RelDateLocale` (a struct of 15 proc fields) plus a plural indexer.

## File layout

- `langs.odin` — `Lang :: enum {English, Russian}` + `plural_idx_by_lang`
- `english.odin` — `EnglishDateLocale`
- `russian.odin` — `RussianDateLocale`
- `relative_date.odin` — `RelDateLocale` type, `Minute/Hour/Day_Secs` constants, `format_rel_date`
- `i18n_test.odin` — tests

## Type quirks

- `RelDateLocale` is a **struct of proc fields**, not a table of strings — the phrase procs allocate with `fmt.aprintf` (or return literal strings). Oldest strings the caller `delete`s.
- Plural forms: English has 2 (`0` singular / `1` plural), Russian has 3 (`0` one / `1` few / `2` many) via `plural_idx_russian`. All Russian phrase procs dispatch through it.
- `format_rel_date(some_time, now, date_locale)` thresholds (delta seconds): `< 30` → "just then", `< 2 minutes` → "1 minute"/"in a minute", `< 2 hours` → "1 hour"/"in an hour" (checked via `delta / Hour_Secs == 1`), `< 2 days` → "yesterday"/"tomorrow", else days. The `proc(..., allocator := context.allocator)` fields must honor the passed allocator.
- Locale procs should match the existing naming/bias conventions (e.g. English singular forms say "a minute ago" while Russian says the plural-form word).

## Testing

```bash
odin test i18n     # from the repo root
```

- Tests cover plural indices for both languages, English/Russian locale phrases (e.g. 1 день / 2 дня / 5 дней назад), and `format_rel_date` for past and future times.
- Leak `WARN` lines from the nightly Odin's memory tracker appear for the allocated phrase strings but WARNs do NOT fail tests.