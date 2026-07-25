# Trenchcoat overlay: time

_Paradigm: distinct-name wrappers in elicitation core (`*Select`, hand-written newtypes). Shadow mirrors are tracked separately._

## Summary

| Metric | Count |
|--------|------:|
| Foreign types in inventory | 88 |
| Orphan-blocked (missing serde/schema) | 54 |
| Direct-eligible | 0 |
| With trenchcoat wrapper | 40 |
| With complete trenchcoat | 40 |
| Orphan-blocked & unwrapped | 14 |

## Foreign types

| Foreign type | Effective path | Wrappers | Complete | Orphan-blocked |
|--------------|----------------|----------|--------:|---------------:|
| `time::Date` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `time::Duration` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `time::OffsetDateTime` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `time::PrimitiveDateTime` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `time::Time` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `time::Timestamp` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `time::UtcDateTime` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `time::UtcOffset` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `time::error::ComponentRange` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `time::error::ConversionRange` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `time::error::DifferentVariant` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `time::format_description::Component` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `time::format_description::well_known::Iso8601` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `time::format_description::well_known::Rfc2822` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `time::Error` | unknown | 0 (—) | 0 | no |
| `time::Month` | unknown | 0 (—) | 0 | no |
| `time::Result` | unknown | 0 (—) | 0 | no |
| `time::Weekday` | unknown | 0 (—) | 0 | no |
| `time::error::Format` | unknown | 0 (—) | 0 | no |
| `time::error::InvalidFormatDescription` | unknown | 0 (—) | 0 | no |
| `time::error::InvalidVariant` | unknown | 0 (—) | 0 | no |
| `time::error::Parse` | unknown | 0 (—) | 0 | no |
| `time::error::ParseFromDescription` | unknown | 0 (—) | 0 | no |
| `time::error::TryFromParsed` | unknown | 0 (—) | 0 | no |
| `time::format_description::BorrowedFormatItem` | unknown | 0 (—) | 0 | no |
| `time::format_description::FormatDescriptionV3` | unknown | 0 (—) | 0 | no |
| `time::format_description::OwnedFormatItem` | unknown | 0 (—) | 0 | no |
| `time::format_description::StaticFormatDescription` | unknown | 0 (—) | 0 | no |
| `time::format_description::modifier::Hour` | unknown | 0 (—) | 0 | no |
| `time::format_description::modifier::Month` | unknown | 0 (—) | 0 | no |
| `time::format_description::modifier::MonthRepr` | unknown | 0 (—) | 0 | no |
| `time::format_description::modifier::UnixTimestamp` | unknown | 0 (—) | 0 | no |
| `time::format_description::modifier::UnixTimestampPrecision` | unknown | 0 (—) | 0 | no |
| `time::format_description::modifier::WeekNumber` | unknown | 0 (—) | 0 | no |
| `time::format_description::modifier::WeekNumberRepr` | unknown | 0 (—) | 0 | no |
| `time::format_description::modifier::Weekday` | unknown | 0 (—) | 0 | no |
| `time::format_description::modifier::WeekdayRepr` | unknown | 0 (—) | 0 | no |
| `time::format_description::modifier::Year` | unknown | 0 (—) | 0 | no |
| `time::format_description::modifier::YearRange` | unknown | 0 (—) | 0 | no |
| `time::format_description::modifier::YearRepr` | unknown | 0 (—) | 0 | no |
| `time::format_description::well_known::Rfc3339` | unknown | 0 (—) | 0 | no |
| `time::format_description::well_known::iso8601::Config` | unknown | 0 (—) | 0 | no |
| `time::format_description::well_known::iso8601::DateKind` | unknown | 0 (—) | 0 | no |
| `time::format_description::well_known::iso8601::EncodedConfig` | unknown | 0 (—) | 0 | no |
| `time::format_description::well_known::iso8601::FormattedComponents` | unknown | 0 (—) | 0 | no |
| `time::format_description::well_known::iso8601::OffsetPrecision` | unknown | 0 (—) | 0 | no |
| `time::format_description::well_known::iso8601::TimePrecision` | unknown | 0 (—) | 0 | no |
| `time::parsing::Parsed` | unknown | 0 (—) | 0 | no |
| `time::format_description::modifier::CalendarYearCenturyExtendedRange` | trenchcoat (complete) | 1 (elicitation::verification::types::datetimes::FmtCalendarYearCenturyExtendedRangeWrap) | 1 | yes |
| `time::format_description::modifier::CalendarYearCenturyStandardRange` | trenchcoat (complete) | 1 (elicitation::verification::types::datetimes::FmtCalendarYearCenturyStandardRangeWrap) | 1 | yes |
| `time::format_description::modifier::CalendarYearFullExtendedRange` | trenchcoat (complete) | 1 (elicitation::verification::types::datetimes::FmtCalendarYearFullExtendedRangeWrap) | 1 | yes |
| `time::format_description::modifier::CalendarYearFullStandardRange` | trenchcoat (complete) | 1 (elicitation::verification::types::datetimes::FmtCalendarYearFullStandardRangeWrap) | 1 | yes |
| `time::format_description::modifier::CalendarYearLastTwo` | trenchcoat (complete) | 1 (elicitation::verification::types::datetimes::FmtCalendarYearLastTwoWrap) | 1 | yes |
| `time::format_description::modifier::Day` | trenchcoat (complete) | 1 (elicitation::verification::types::datetimes::FmtDayWrap) | 1 | yes |
| `time::format_description::modifier::End` | trenchcoat (complete) | 1 (elicitation::verification::types::datetimes::FmtEndWrap) | 1 | yes |
| `time::format_description::modifier::Hour12` | trenchcoat (complete) | 1 (elicitation::verification::types::datetimes::FmtHour12Wrap) | 1 | yes |
| `time::format_description::modifier::Hour24` | trenchcoat (complete) | 1 (elicitation::verification::types::datetimes::FmtHour24Wrap) | 1 | yes |
| `time::format_description::modifier::Ignore` | trenchcoat (complete) | 1 (elicitation::verification::types::datetimes::FmtIgnoreWrap) | 1 | yes |
| `time::format_description::modifier::IsoYearCenturyExtendedRange` | trenchcoat (complete) | 1 (elicitation::verification::types::datetimes::FmtIsoYearCenturyExtendedRangeWrap) | 1 | yes |
| `time::format_description::modifier::IsoYearCenturyStandardRange` | trenchcoat (complete) | 1 (elicitation::verification::types::datetimes::FmtIsoYearCenturyStandardRangeWrap) | 1 | yes |
| `time::format_description::modifier::IsoYearFullExtendedRange` | trenchcoat (complete) | 1 (elicitation::verification::types::datetimes::FmtIsoYearFullExtendedRangeWrap) | 1 | yes |
| `time::format_description::modifier::IsoYearFullStandardRange` | trenchcoat (complete) | 1 (elicitation::verification::types::datetimes::FmtIsoYearFullStandardRangeWrap) | 1 | yes |
| `time::format_description::modifier::IsoYearLastTwo` | trenchcoat (complete) | 1 (elicitation::verification::types::datetimes::FmtIsoYearLastTwoWrap) | 1 | yes |
| `time::format_description::modifier::Minute` | trenchcoat (complete) | 1 (elicitation::verification::types::datetimes::FmtMinuteWrap) | 1 | yes |
| `time::format_description::modifier::MonthLong` | trenchcoat (complete) | 1 (elicitation::verification::types::datetimes::FmtMonthLongWrap) | 1 | yes |
| `time::format_description::modifier::MonthNumerical` | trenchcoat (complete) | 1 (elicitation::verification::types::datetimes::FmtMonthNumericalWrap) | 1 | yes |
| `time::format_description::modifier::MonthShort` | trenchcoat (complete) | 1 (elicitation::verification::types::datetimes::FmtMonthShortWrap) | 1 | yes |
| `time::format_description::modifier::OffsetHour` | trenchcoat (complete) | 1 (elicitation::verification::types::datetimes::FmtOffsetHourWrap) | 1 | yes |
| `time::format_description::modifier::OffsetMinute` | trenchcoat (complete) | 1 (elicitation::verification::types::datetimes::FmtOffsetMinuteWrap) | 1 | yes |
| `time::format_description::modifier::OffsetSecond` | trenchcoat (complete) | 1 (elicitation::verification::types::datetimes::FmtOffsetSecondWrap) | 1 | yes |
| `time::format_description::modifier::Ordinal` | trenchcoat (complete) | 1 (elicitation::verification::types::datetimes::FmtOrdinalWrap) | 1 | yes |
| `time::format_description::modifier::Padding` | trenchcoat (complete) | 1 (elicitation::verification::types::datetimes::FmtPaddingWrap) | 1 | yes |
| `time::format_description::modifier::Period` | trenchcoat (complete) | 1 (elicitation::verification::types::datetimes::FmtPeriodWrap) | 1 | yes |
| `time::format_description::modifier::Second` | trenchcoat (complete) | 1 (elicitation::verification::types::datetimes::FmtSecondWrap) | 1 | yes |
| `time::format_description::modifier::Subsecond` | trenchcoat (complete) | 1 (elicitation::verification::types::datetimes::FmtSubsecondWrap) | 1 | yes |
| `time::format_description::modifier::SubsecondDigits` | trenchcoat (complete) | 1 (elicitation::verification::types::datetimes::FmtSubsecondDigitsWrap) | 1 | yes |
| `time::format_description::modifier::TrailingInput` | trenchcoat (complete) | 1 (elicitation::verification::types::datetimes::FmtTrailingInputWrap) | 1 | yes |
| `time::format_description::modifier::UnixTimestampMicrosecond` | trenchcoat (complete) | 1 (elicitation::verification::types::datetimes::FmtUnixTimestampMicrosecondWrap) | 1 | yes |
| `time::format_description::modifier::UnixTimestampMillisecond` | trenchcoat (complete) | 1 (elicitation::verification::types::datetimes::FmtUnixTimestampMillisecondWrap) | 1 | yes |
| `time::format_description::modifier::UnixTimestampNanosecond` | trenchcoat (complete) | 1 (elicitation::verification::types::datetimes::FmtUnixTimestampNanosecondWrap) | 1 | yes |
| `time::format_description::modifier::UnixTimestampSecond` | trenchcoat (complete) | 1 (elicitation::verification::types::datetimes::FmtUnixTimestampSecondWrap) | 1 | yes |
| `time::format_description::modifier::WeekNumberIso` | trenchcoat (complete) | 1 (elicitation::verification::types::datetimes::FmtWeekNumberIsoWrap) | 1 | yes |
| `time::format_description::modifier::WeekNumberMonday` | trenchcoat (complete) | 1 (elicitation::verification::types::datetimes::FmtWeekNumberMondayWrap) | 1 | yes |
| `time::format_description::modifier::WeekNumberSunday` | trenchcoat (complete) | 1 (elicitation::verification::types::datetimes::FmtWeekNumberSundayWrap) | 1 | yes |
| `time::format_description::modifier::WeekdayLong` | trenchcoat (complete) | 1 (elicitation::verification::types::datetimes::FmtWeekdayLongWrap) | 1 | yes |
| `time::format_description::modifier::WeekdayMonday` | trenchcoat (complete) | 1 (elicitation::verification::types::datetimes::FmtWeekdayMondayWrap) | 1 | yes |
| `time::format_description::modifier::WeekdayShort` | trenchcoat (complete) | 1 (elicitation::verification::types::datetimes::FmtWeekdayShortWrap) | 1 | yes |
| `time::format_description::modifier::WeekdaySunday` | trenchcoat (complete) | 1 (elicitation::verification::types::datetimes::FmtWeekdaySundayWrap) | 1 | yes |
