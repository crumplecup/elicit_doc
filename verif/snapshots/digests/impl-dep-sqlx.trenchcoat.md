# Trenchcoat overlay: sqlx

_Paradigm: distinct-name wrappers in elicitation core (`*Select`, hand-written newtypes). Shadow mirrors are tracked separately._

## Summary

| Metric | Count |
|--------|------:|
| Foreign types in inventory | 36 |
| Orphan-blocked (missing serde/schema) | 0 |
| Direct-eligible | 0 |
| With trenchcoat wrapper | 0 |
| With complete trenchcoat | 0 |
| Orphan-blocked & unwrapped | 0 |

## Foreign types

| Foreign type | Effective path | Wrappers | Complete | Orphan-blocked |
|--------------|----------------|----------|--------:|---------------:|
| `sqlx::Any` | unknown | 0 (—) | 0 | no |
| `sqlx::Error` | unknown | 0 (—) | 0 | no |
| `sqlx::MySql` | unknown | 0 (—) | 0 | no |
| `sqlx::MySqlConnection` | unknown | 0 (—) | 0 | no |
| `sqlx::MySqlPool` | unknown | 0 (—) | 0 | no |
| `sqlx::MySqlTransaction` | unknown | 0 (—) | 0 | no |
| `sqlx::PgConnection` | unknown | 0 (—) | 0 | no |
| `sqlx::PgPool` | unknown | 0 (—) | 0 | no |
| `sqlx::PgTransaction` | unknown | 0 (—) | 0 | no |
| `sqlx::Pool` | unknown | 0 (—) | 0 | no |
| `sqlx::Postgres` | unknown | 0 (—) | 0 | no |
| `sqlx::QueryBuilder` | unknown | 0 (—) | 0 | no |
| `sqlx::RawSql` | unknown | 0 (—) | 0 | no |
| `sqlx::Result` | unknown | 0 (—) | 0 | no |
| `sqlx::Sqlite` | unknown | 0 (—) | 0 | no |
| `sqlx::SqliteConnection` | unknown | 0 (—) | 0 | no |
| `sqlx::SqlitePool` | unknown | 0 (—) | 0 | no |
| `sqlx::SqliteTransaction` | unknown | 0 (—) | 0 | no |
| `sqlx::Transaction` | unknown | 0 (—) | 0 | no |
| `sqlx::any::AnyArguments` | unknown | 0 (—) | 0 | no |
| `sqlx::any::AnyConnectOptions` | unknown | 0 (—) | 0 | no |
| `sqlx::any::AnyKind` | unknown | 0 (—) | 0 | no |
| `sqlx::any::AnyPoolOptions` | unknown | 0 (—) | 0 | no |
| `sqlx::any::AnyQueryResult` | unknown | 0 (—) | 0 | no |
| `sqlx::any::AnyRow` | unknown | 0 (—) | 0 | no |
| `sqlx::any::AnyStatement` | unknown | 0 (—) | 0 | no |
| `sqlx::any::AnyTransactionManager` | unknown | 0 (—) | 0 | no |
| `sqlx::any::AnyTypeInfo` | unknown | 0 (—) | 0 | no |
| `sqlx::any::AnyTypeInfoKind` | unknown | 0 (—) | 0 | no |
| `sqlx::any::AnyValue` | unknown | 0 (—) | 0 | no |
| `sqlx::any::AnyValueRef` | unknown | 0 (—) | 0 | no |
| `sqlx::encode::IsNull` | unknown | 0 (—) | 0 | no |
| `sqlx::query::Map` | unknown | 0 (—) | 0 | no |
| `sqlx::query::Query` | unknown | 0 (—) | 0 | no |
| `sqlx::query::QueryAs` | unknown | 0 (—) | 0 | no |
| `sqlx::query::QueryScalar` | unknown | 0 (—) | 0 | no |
