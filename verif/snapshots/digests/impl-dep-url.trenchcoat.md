# Trenchcoat overlay: url

_Paradigm: distinct-name wrappers in elicitation core (`*Select`, hand-written newtypes). Shadow mirrors are tracked separately._

## Summary

| Metric | Count |
|--------|------:|
| Foreign types in inventory | 10 |
| Orphan-blocked (missing serde/schema) | 3 |
| Direct-eligible | 0 |
| With trenchcoat wrapper | 1 |
| With complete trenchcoat | 1 |
| Orphan-blocked & unwrapped | 2 |

## Foreign types

| Foreign type | Effective path | Wrappers | Complete | Orphan-blocked |
|--------------|----------------|----------|--------:|---------------:|
| `url::Host` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `url::SyntaxViolation` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `url::OpaqueOrigin` | unknown | 0 (—) | 0 | no |
| `url::Origin` | unknown | 0 (—) | 0 | no |
| `url::ParseError` | unknown | 0 (—) | 0 | no |
| `url::ParseOptions` | unknown | 0 (—) | 0 | no |
| `url::PathSegmentsMut` | unknown | 0 (—) | 0 | no |
| `url::Position` | unknown | 0 (—) | 0 | no |
| `url::UrlQuery` | unknown | 0 (—) | 0 | no |
| `url::Url` | trenchcoat (complete) | 5 (elicitation::verification::types::urls::UrlCanBeBase; elicitation::verification::types::urls::UrlHttp; elicitation::verification::types::urls::UrlHttps; elicitation::verification::types::urls::UrlValid; elicitation::verification::types::urls::UrlWithHost) | 5 | yes |
