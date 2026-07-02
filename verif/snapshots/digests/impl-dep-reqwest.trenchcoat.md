# Trenchcoat overlay: reqwest

_Paradigm: distinct-name wrappers in elicitation core (`*Select`, hand-written newtypes). Shadow mirrors are tracked separately._

## Summary

| Metric | Count |
|--------|------:|
| Foreign types in inventory | 25 |
| Orphan-blocked (missing serde/schema) | 7 |
| Direct-eligible | 0 |
| With trenchcoat wrapper | 5 |
| With complete trenchcoat | 5 |
| Orphan-blocked & unwrapped | 7 |

## Foreign types

| Foreign type | Effective path | Wrappers | Complete | Orphan-blocked |
|--------------|----------------|----------|--------:|---------------:|
| `reqwest::Body` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `reqwest::Client` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `reqwest::Error` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `reqwest::Request` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `reqwest::RequestBuilder` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `reqwest::Response` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `reqwest::tls::Version` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `reqwest::Certificate` | unknown | 0 (—) | 0 | no |
| `reqwest::ClientBuilder` | unknown | 0 (—) | 0 | no |
| `reqwest::Identity` | unknown | 0 (—) | 0 | no |
| `reqwest::NoProxy` | unknown | 0 (—) | 0 | no |
| `reqwest::Proxy` | unknown | 0 (—) | 0 | no |
| `reqwest::Result` | unknown | 0 (—) | 0 | no |
| `reqwest::Upgraded` | unknown | 0 (—) | 0 | no |
| `reqwest::cookie::Cookie` | unknown | 0 (—) | 0 | no |
| `reqwest::dns::Addrs` | unknown | 0 (—) | 0 | no |
| `reqwest::dns::Name` | unknown | 0 (—) | 0 | no |
| `reqwest::dns::Resolving` | unknown | 0 (—) | 0 | no |
| `reqwest::redirect::Action` | unknown | 0 (—) | 0 | no |
| `reqwest::redirect::Attempt` | unknown | 0 (—) | 0 | no |
| `reqwest::cookie::Jar` | trenchcoat (complete) | 1 (elicitation::primitives::http::cookie::ReqwestCookieJar) | 1 | no |
| `reqwest::redirect::Policy` | trenchcoat (complete) | 1 (elicitation::primitives::http::redirect::ReqwestRedirectPolicy) | 1 | no |
| `reqwest::retry::Builder` | trenchcoat (complete) | 1 (elicitation::primitives::http::retry::ReqwestRetryBuilder) | 1 | no |
| `reqwest::tls::CertificateRevocationList` | trenchcoat (complete) | 1 (elicitation::primitives::http::tls::ReqwestCertificateRevocationList) | 1 | no |
| `reqwest::tls::TlsInfo` | trenchcoat (complete) | 1 (elicitation::primitives::http::tls::ReqwestTlsInfo) | 1 | no |
