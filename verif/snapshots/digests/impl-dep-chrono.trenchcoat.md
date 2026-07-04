# Trenchcoat overlay: chrono

_Paradigm: distinct-name wrappers in elicitation core (`*Select`, hand-written newtypes). Shadow mirrors are tracked separately._

## Summary

| Metric | Count |
|--------|------:|
| Foreign types in inventory | 42 |
| Orphan-blocked (missing serde/schema) | 35 |
| Direct-eligible | 0 |
| With trenchcoat wrapper | 12 |
| With complete trenchcoat | 12 |
| Orphan-blocked & unwrapped | 24 |

## Foreign types

| Foreign type | Effective path | Wrappers | Complete | Orphan-blocked |
|--------------|----------------|----------|--------:|---------------:|
| `chrono::DateTime` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `chrono::Days` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `chrono::FixedOffset` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `chrono::IsoWeek` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `chrono::Local` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `chrono::Month` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `chrono::Months` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `chrono::NaiveDate` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `chrono::NaiveDateTime` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `chrono::NaiveTime` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `chrono::NaiveWeek` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `chrono::OutOfRangeError` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `chrono::ParseError` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `chrono::ParseMonthError` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `chrono::ParseWeekdayError` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `chrono::RoundingError` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `chrono::SecondsFormat` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `chrono::TimeDelta` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `chrono::Utc` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `chrono::Weekday` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `chrono::WeekdaySet` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `chrono::format::Parsed` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `chrono::naive::NaiveDateDaysIterator` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `chrono::naive::NaiveDateWeeksIterator` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `chrono::Date` | unknown | 0 (—) | 0 | no |
| `chrono::Duration` | unknown | 0 (—) | 0 | no |
| `chrono::MappedLocalTime` | unknown | 0 (—) | 0 | no |
| `chrono::ParseResult` | unknown | 0 (—) | 0 | no |
| `chrono::format::DelayedFormat` | unknown | 0 (—) | 0 | no |
| `chrono::format::StrftimeItems` | unknown | 0 (—) | 0 | no |
| `chrono::OutOfRange` | trenchcoat (complete) | 1 (elicitation::datetime_chrono::OutOfRangeWrap) | 1 | yes |
| `chrono::format::Colons` | trenchcoat (complete) | 1 (elicitation::datetime_chrono::ColonsSelect) | 1 | yes |
| `chrono::format::Fixed` | trenchcoat (complete) | 1 (elicitation::datetime_chrono::FixedSelect) | 1 | yes |
| `chrono::format::InternalFixed` | trenchcoat (complete) | 1 (elicitation::datetime_chrono::InternalFixedWrap) | 1 | yes |
| `chrono::format::InternalNumeric` | trenchcoat (complete) | 1 (elicitation::datetime_chrono::InternalNumericWrap) | 1 | yes |
| `chrono::format::Item` | trenchcoat (complete) | 1 (elicitation::datetime_chrono::OwnedItem) | 1 | no |
| `chrono::format::Numeric` | trenchcoat (complete) | 1 (elicitation::datetime_chrono::NumericSelect) | 1 | yes |
| `chrono::format::OffsetFormat` | trenchcoat (complete) | 1 (elicitation::datetime_chrono::OffsetFormatWrap) | 1 | yes |
| `chrono::format::OffsetPrecision` | trenchcoat (complete) | 1 (elicitation::datetime_chrono::OffsetPrecisionSelect) | 1 | yes |
| `chrono::format::Pad` | trenchcoat (complete) | 1 (elicitation::datetime_chrono::PadSelect) | 1 | yes |
| `chrono::format::ParseErrorKind` | trenchcoat (complete) | 1 (elicitation::datetime_chrono::ParseErrorKindSelect) | 1 | yes |
| `chrono::offset::LocalResult` | trenchcoat (complete) | 1 (elicitation::datetime_chrono::LocalResultWrap) | 1 | yes |
