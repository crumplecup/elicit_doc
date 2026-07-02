# Trenchcoat overlay: csv

_Paradigm: distinct-name wrappers in elicitation core (`*Select`, hand-written newtypes). Shadow mirrors are tracked separately._

## Summary

| Metric | Count |
|--------|------:|
| Foreign types in inventory | 28 |
| Orphan-blocked (missing serde/schema) | 0 |
| Direct-eligible | 0 |
| With trenchcoat wrapper | 3 |
| With complete trenchcoat | 3 |
| Orphan-blocked & unwrapped | 0 |

## Foreign types

| Foreign type | Effective path | Wrappers | Complete | Orphan-blocked |
|--------------|----------------|----------|--------:|---------------:|
| `csv::ByteRecord` | unknown | 0 (—) | 0 | no |
| `csv::ByteRecordIter` | unknown | 0 (—) | 0 | no |
| `csv::ByteRecordsIntoIter` | unknown | 0 (—) | 0 | no |
| `csv::ByteRecordsIter` | unknown | 0 (—) | 0 | no |
| `csv::DeserializeError` | unknown | 0 (—) | 0 | no |
| `csv::DeserializeErrorKind` | unknown | 0 (—) | 0 | no |
| `csv::DeserializeRecordsIntoIter` | unknown | 0 (—) | 0 | no |
| `csv::DeserializeRecordsIter` | unknown | 0 (—) | 0 | no |
| `csv::Error` | unknown | 0 (—) | 0 | no |
| `csv::ErrorKind` | unknown | 0 (—) | 0 | no |
| `csv::FromUtf8Error` | unknown | 0 (—) | 0 | no |
| `csv::IntoInnerError` | unknown | 0 (—) | 0 | no |
| `csv::Position` | unknown | 0 (—) | 0 | no |
| `csv::Reader` | unknown | 0 (—) | 0 | no |
| `csv::ReaderBuilder` | unknown | 0 (—) | 0 | no |
| `csv::Result` | unknown | 0 (—) | 0 | no |
| `csv::StringRecord` | unknown | 0 (—) | 0 | no |
| `csv::StringRecordIter` | unknown | 0 (—) | 0 | no |
| `csv::StringRecordsIntoIter` | unknown | 0 (—) | 0 | no |
| `csv::StringRecordsIter` | unknown | 0 (—) | 0 | no |
| `csv::Utf8Error` | unknown | 0 (—) | 0 | no |
| `csv::Writer` | unknown | 0 (—) | 0 | no |
| `csv::WriterBuilder` | unknown | 0 (—) | 0 | no |
| `csv_core::QuoteStyle` | unknown | 0 (—) | 0 | no |
| `csv_core::Terminator` | unknown | 0 (—) | 0 | no |
| `csv::QuoteStyle` | trenchcoat (complete) | 1 (elicitation::primitives::csv_types::quote_style::CsvQuoteStyle) | 1 | no |
| `csv::Terminator` | trenchcoat (complete) | 1 (elicitation::primitives::csv_types::terminator::CsvTerminator) | 1 | no |
| `csv::Trim` | trenchcoat (complete) | 1 (elicitation::primitives::csv_types::trim::CsvTrim) | 1 | no |
