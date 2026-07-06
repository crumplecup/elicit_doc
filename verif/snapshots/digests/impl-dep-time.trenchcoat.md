# Trenchcoat overlay: time

_Paradigm: distinct-name wrappers in elicitation core (`*Select`, hand-written newtypes). Shadow mirrors are tracked separately._

## Summary

| Metric | Count |
|--------|------:|
| Foreign types in inventory | 60 |
| Orphan-blocked (missing serde/schema) | 9 |
| Direct-eligible | 0 |
| With trenchcoat wrapper | 0 |
| With complete trenchcoat | 0 |
| Orphan-blocked & unwrapped | 9 |

## Foreign types

| Foreign type | Effective path | Wrappers | Complete | Orphan-blocked |
|--------------|----------------|----------|--------:|---------------:|
| `time::Date` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `time::Duration` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `time::OffsetDateTime` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `time::PrimitiveDateTime` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `time::Time` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `time::UtcDateTime` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `time::UtcOffset` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `time::error::ComponentRange` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `time::error::ConversionRange` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `time::Error` | unknown | 0 (—) | 0 | no |
| `time::Month` | unknown | 0 (—) | 0 | no |
| `time::Result` | unknown | 0 (—) | 0 | no |
| `time::Weekday` | unknown | 0 (—) | 0 | no |
| `time::error::DifferentVariant` | unknown | 0 (—) | 0 | no |
| `time::error::Format` | unknown | 0 (—) | 0 | no |
| `time::error::InvalidFormatDescription` | unknown | 0 (—) | 0 | no |
| `time::error::InvalidVariant` | unknown | 0 (—) | 0 | no |
| `time::error::Parse` | unknown | 0 (—) | 0 | no |
| `time::error::ParseFromDescription` | unknown | 0 (—) | 0 | no |
| `time::error::TryFromParsed` | unknown | 0 (—) | 0 | no |
| `time::format_description::BorrowedFormatItem` | unknown | 0 (—) | 0 | no |
| `time::format_description::Component` | unknown | 0 (—) | 0 | no |
| `time::format_description::OwnedFormatItem` | unknown | 0 (—) | 0 | no |
| `time::format_description::StaticFormatDescription` | unknown | 0 (—) | 0 | no |
| `time::format_description::modifier::Day` | unknown | 0 (—) | 0 | no |
| `time::format_description::modifier::End` | unknown | 0 (—) | 0 | no |
| `time::format_description::modifier::Hour` | unknown | 0 (—) | 0 | no |
| `time::format_description::modifier::Ignore` | unknown | 0 (—) | 0 | no |
| `time::format_description::modifier::Minute` | unknown | 0 (—) | 0 | no |
| `time::format_description::modifier::Month` | unknown | 0 (—) | 0 | no |
| `time::format_description::modifier::MonthRepr` | unknown | 0 (—) | 0 | no |
| `time::format_description::modifier::OffsetHour` | unknown | 0 (—) | 0 | no |
| `time::format_description::modifier::OffsetMinute` | unknown | 0 (—) | 0 | no |
| `time::format_description::modifier::OffsetSecond` | unknown | 0 (—) | 0 | no |
| `time::format_description::modifier::Ordinal` | unknown | 0 (—) | 0 | no |
| `time::format_description::modifier::Padding` | unknown | 0 (—) | 0 | no |
| `time::format_description::modifier::Period` | unknown | 0 (—) | 0 | no |
| `time::format_description::modifier::Second` | unknown | 0 (—) | 0 | no |
| `time::format_description::modifier::Subsecond` | unknown | 0 (—) | 0 | no |
| `time::format_description::modifier::SubsecondDigits` | unknown | 0 (—) | 0 | no |
| `time::format_description::modifier::TrailingInput` | unknown | 0 (—) | 0 | no |
| `time::format_description::modifier::UnixTimestamp` | unknown | 0 (—) | 0 | no |
| `time::format_description::modifier::UnixTimestampPrecision` | unknown | 0 (—) | 0 | no |
| `time::format_description::modifier::WeekNumber` | unknown | 0 (—) | 0 | no |
| `time::format_description::modifier::WeekNumberRepr` | unknown | 0 (—) | 0 | no |
| `time::format_description::modifier::Weekday` | unknown | 0 (—) | 0 | no |
| `time::format_description::modifier::WeekdayRepr` | unknown | 0 (—) | 0 | no |
| `time::format_description::modifier::Year` | unknown | 0 (—) | 0 | no |
| `time::format_description::modifier::YearRange` | unknown | 0 (—) | 0 | no |
| `time::format_description::modifier::YearRepr` | unknown | 0 (—) | 0 | no |
| `time::format_description::well_known::Iso8601` | unknown | 0 (—) | 0 | no |
| `time::format_description::well_known::Rfc2822` | unknown | 0 (—) | 0 | no |
| `time::format_description::well_known::Rfc3339` | unknown | 0 (—) | 0 | no |
| `time::format_description::well_known::iso8601::Config` | unknown | 0 (—) | 0 | no |
| `time::format_description::well_known::iso8601::DateKind` | unknown | 0 (—) | 0 | no |
| `time::format_description::well_known::iso8601::EncodedConfig` | unknown | 0 (—) | 0 | no |
| `time::format_description::well_known::iso8601::FormattedComponents` | unknown | 0 (—) | 0 | no |
| `time::format_description::well_known::iso8601::OffsetPrecision` | unknown | 0 (—) | 0 | no |
| `time::format_description::well_known::iso8601::TimePrecision` | unknown | 0 (—) | 0 | no |
| `time::parsing::Parsed` | unknown | 0 (—) | 0 | no |
