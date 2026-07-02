# Trenchcoat overlay: jiff

_Paradigm: distinct-name wrappers in elicitation core (`*Select`, hand-written newtypes). Shadow mirrors are tracked separately._

## Summary

| Metric | Count |
|--------|------:|
| Foreign types in inventory | 90 |
| Orphan-blocked (missing serde/schema) | 8 |
| Direct-eligible | 0 |
| With trenchcoat wrapper | 0 |
| With complete trenchcoat | 0 |
| Orphan-blocked & unwrapped | 8 |

## Foreign types

| Foreign type | Effective path | Wrappers | Complete | Orphan-blocked |
|--------------|----------------|----------|--------:|---------------:|
| `jiff::SignedDuration` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `jiff::Span` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `jiff::Timestamp` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `jiff::Zoned` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `jiff::civil::Date` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `jiff::civil::DateTime` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `jiff::civil::ISOWeekDate` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `jiff::civil::Time` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `jiff::Error` | unknown | 0 (—) | 0 | no |
| `jiff::RoundMode` | unknown | 0 (—) | 0 | no |
| `jiff::SignedDurationRound` | unknown | 0 (—) | 0 | no |
| `jiff::SpanArithmetic` | unknown | 0 (—) | 0 | no |
| `jiff::SpanCompare` | unknown | 0 (—) | 0 | no |
| `jiff::SpanFieldwise` | unknown | 0 (—) | 0 | no |
| `jiff::SpanRelativeTo` | unknown | 0 (—) | 0 | no |
| `jiff::SpanRound` | unknown | 0 (—) | 0 | no |
| `jiff::SpanTotal` | unknown | 0 (—) | 0 | no |
| `jiff::TimestampArithmetic` | unknown | 0 (—) | 0 | no |
| `jiff::TimestampDifference` | unknown | 0 (—) | 0 | no |
| `jiff::TimestampDisplayWithOffset` | unknown | 0 (—) | 0 | no |
| `jiff::TimestampRound` | unknown | 0 (—) | 0 | no |
| `jiff::TimestampSeries` | unknown | 0 (—) | 0 | no |
| `jiff::Unit` | unknown | 0 (—) | 0 | no |
| `jiff::ZonedArithmetic` | unknown | 0 (—) | 0 | no |
| `jiff::ZonedDifference` | unknown | 0 (—) | 0 | no |
| `jiff::ZonedRound` | unknown | 0 (—) | 0 | no |
| `jiff::ZonedSeries` | unknown | 0 (—) | 0 | no |
| `jiff::ZonedWith` | unknown | 0 (—) | 0 | no |
| `jiff::civil::DateArithmetic` | unknown | 0 (—) | 0 | no |
| `jiff::civil::DateDifference` | unknown | 0 (—) | 0 | no |
| `jiff::civil::DateSeries` | unknown | 0 (—) | 0 | no |
| `jiff::civil::DateTimeArithmetic` | unknown | 0 (—) | 0 | no |
| `jiff::civil::DateTimeDifference` | unknown | 0 (—) | 0 | no |
| `jiff::civil::DateTimeRound` | unknown | 0 (—) | 0 | no |
| `jiff::civil::DateTimeSeries` | unknown | 0 (—) | 0 | no |
| `jiff::civil::DateTimeWith` | unknown | 0 (—) | 0 | no |
| `jiff::civil::DateWith` | unknown | 0 (—) | 0 | no |
| `jiff::civil::Era` | unknown | 0 (—) | 0 | no |
| `jiff::civil::TimeArithmetic` | unknown | 0 (—) | 0 | no |
| `jiff::civil::TimeDifference` | unknown | 0 (—) | 0 | no |
| `jiff::civil::TimeRound` | unknown | 0 (—) | 0 | no |
| `jiff::civil::TimeSeries` | unknown | 0 (—) | 0 | no |
| `jiff::civil::TimeWith` | unknown | 0 (—) | 0 | no |
| `jiff::civil::Weekday` | unknown | 0 (—) | 0 | no |
| `jiff::civil::WeekdaysForward` | unknown | 0 (—) | 0 | no |
| `jiff::civil::WeekdaysReverse` | unknown | 0 (—) | 0 | no |
| `jiff::fmt::StdFmtWrite` | unknown | 0 (—) | 0 | no |
| `jiff::fmt::StdIoWrite` | unknown | 0 (—) | 0 | no |
| `jiff::fmt::friendly::Designator` | unknown | 0 (—) | 0 | no |
| `jiff::fmt::friendly::Direction` | unknown | 0 (—) | 0 | no |
| `jiff::fmt::friendly::FractionalUnit` | unknown | 0 (—) | 0 | no |
| `jiff::fmt::friendly::Spacing` | unknown | 0 (—) | 0 | no |
| `jiff::fmt::friendly::SpanParser` | unknown | 0 (—) | 0 | no |
| `jiff::fmt::friendly::SpanPrinter` | unknown | 0 (—) | 0 | no |
| `jiff::fmt::rfc2822::DateTimeParser` | unknown | 0 (—) | 0 | no |
| `jiff::fmt::rfc2822::DateTimePrinter` | unknown | 0 (—) | 0 | no |
| `jiff::fmt::strtime::BrokenDownTime` | unknown | 0 (—) | 0 | no |
| `jiff::fmt::strtime::Config` | unknown | 0 (—) | 0 | no |
| `jiff::fmt::strtime::DefaultCustom` | unknown | 0 (—) | 0 | no |
| `jiff::fmt::strtime::Display` | unknown | 0 (—) | 0 | no |
| `jiff::fmt::strtime::Extension` | unknown | 0 (—) | 0 | no |
| `jiff::fmt::strtime::Meridiem` | unknown | 0 (—) | 0 | no |
| `jiff::fmt::strtime::PosixCustom` | unknown | 0 (—) | 0 | no |
| `jiff::fmt::temporal::DateTimeParser` | unknown | 0 (—) | 0 | no |
| `jiff::fmt::temporal::DateTimePrinter` | unknown | 0 (—) | 0 | no |
| `jiff::fmt::temporal::Pieces` | unknown | 0 (—) | 0 | no |
| `jiff::fmt::temporal::PiecesNumericOffset` | unknown | 0 (—) | 0 | no |
| `jiff::fmt::temporal::PiecesOffset` | unknown | 0 (—) | 0 | no |
| `jiff::fmt::temporal::SpanParser` | unknown | 0 (—) | 0 | no |
| `jiff::fmt::temporal::SpanPrinter` | unknown | 0 (—) | 0 | no |
| `jiff::fmt::temporal::TimeZoneAnnotation` | unknown | 0 (—) | 0 | no |
| `jiff::fmt::temporal::TimeZoneAnnotationKind` | unknown | 0 (—) | 0 | no |
| `jiff::fmt::temporal::TimeZoneAnnotationName` | unknown | 0 (—) | 0 | no |
| `jiff::tz::AmbiguousOffset` | unknown | 0 (—) | 0 | no |
| `jiff::tz::AmbiguousTimestamp` | unknown | 0 (—) | 0 | no |
| `jiff::tz::AmbiguousZoned` | unknown | 0 (—) | 0 | no |
| `jiff::tz::Disambiguation` | unknown | 0 (—) | 0 | no |
| `jiff::tz::Dst` | unknown | 0 (—) | 0 | no |
| `jiff::tz::Offset` | unknown | 0 (—) | 0 | no |
| `jiff::tz::OffsetArithmetic` | unknown | 0 (—) | 0 | no |
| `jiff::tz::OffsetConflict` | unknown | 0 (—) | 0 | no |
| `jiff::tz::OffsetRound` | unknown | 0 (—) | 0 | no |
| `jiff::tz::TimeZone` | unknown | 0 (—) | 0 | no |
| `jiff::tz::TimeZoneDatabase` | unknown | 0 (—) | 0 | no |
| `jiff::tz::TimeZoneFollowingTransitions` | unknown | 0 (—) | 0 | no |
| `jiff::tz::TimeZoneName` | unknown | 0 (—) | 0 | no |
| `jiff::tz::TimeZoneNameIter` | unknown | 0 (—) | 0 | no |
| `jiff::tz::TimeZoneOffsetInfo` | unknown | 0 (—) | 0 | no |
| `jiff::tz::TimeZonePrecedingTransitions` | unknown | 0 (—) | 0 | no |
| `jiff::tz::TimeZoneTransition` | unknown | 0 (—) | 0 | no |
