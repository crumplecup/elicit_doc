# Trenchcoat overlay: tower

_Paradigm: distinct-name wrappers in elicitation core (`*Select`, hand-written newtypes). Shadow mirrors are tracked separately._

## Summary

| Metric | Count |
|--------|------:|
| Foreign types in inventory | 107 |
| Orphan-blocked (missing serde/schema) | 0 |
| Direct-eligible | 0 |
| With trenchcoat wrapper | 0 |
| With complete trenchcoat | 0 |
| Orphan-blocked & unwrapped | 0 |

## Foreign types

| Foreign type | Effective path | Wrappers | Complete | Orphan-blocked |
|--------------|----------------|----------|--------:|---------------:|
| `tower::BoxError` | unknown | 0 (—) | 0 | no |
| `tower::ServiceBuilder` | unknown | 0 (—) | 0 | no |
| `tower::balance::error::Discover` | unknown | 0 (—) | 0 | no |
| `tower::balance::p2c::Balance` | unknown | 0 (—) | 0 | no |
| `tower::balance::p2c::MakeBalance` | unknown | 0 (—) | 0 | no |
| `tower::balance::p2c::MakeBalanceLayer` | unknown | 0 (—) | 0 | no |
| `tower::balance::p2c::MakeFuture` | unknown | 0 (—) | 0 | no |
| `tower::buffer::Buffer` | unknown | 0 (—) | 0 | no |
| `tower::buffer::BufferLayer` | unknown | 0 (—) | 0 | no |
| `tower::buffer::error::Closed` | unknown | 0 (—) | 0 | no |
| `tower::buffer::error::ServiceError` | unknown | 0 (—) | 0 | no |
| `tower::buffer::future::ResponseFuture` | unknown | 0 (—) | 0 | no |
| `tower::discover::Change` | unknown | 0 (—) | 0 | no |
| `tower::discover::ServiceList` | unknown | 0 (—) | 0 | no |
| `tower::filter::AsyncFilter` | unknown | 0 (—) | 0 | no |
| `tower::filter::AsyncFilterLayer` | unknown | 0 (—) | 0 | no |
| `tower::filter::Filter` | unknown | 0 (—) | 0 | no |
| `tower::filter::FilterLayer` | unknown | 0 (—) | 0 | no |
| `tower::filter::future::AsyncResponseFuture` | unknown | 0 (—) | 0 | no |
| `tower::filter::future::ResponseFuture` | unknown | 0 (—) | 0 | no |
| `tower::hedge::Future` | unknown | 0 (—) | 0 | no |
| `tower::hedge::Hedge` | unknown | 0 (—) | 0 | no |
| `tower::layer::LayerFn` | unknown | 0 (—) | 0 | no |
| `tower::layer::util::Identity` | unknown | 0 (—) | 0 | no |
| `tower::layer::util::Stack` | unknown | 0 (—) | 0 | no |
| `tower::limit::ConcurrencyLimit` | unknown | 0 (—) | 0 | no |
| `tower::limit::ConcurrencyLimitLayer` | unknown | 0 (—) | 0 | no |
| `tower::limit::GlobalConcurrencyLimitLayer` | unknown | 0 (—) | 0 | no |
| `tower::limit::RateLimit` | unknown | 0 (—) | 0 | no |
| `tower::limit::RateLimitLayer` | unknown | 0 (—) | 0 | no |
| `tower::limit::concurrency::future::ResponseFuture` | unknown | 0 (—) | 0 | no |
| `tower::limit::rate::Rate` | unknown | 0 (—) | 0 | no |
| `tower::load::CompleteOnResponse` | unknown | 0 (—) | 0 | no |
| `tower::load::Constant` | unknown | 0 (—) | 0 | no |
| `tower::load::PeakEwma` | unknown | 0 (—) | 0 | no |
| `tower::load::PeakEwmaDiscover` | unknown | 0 (—) | 0 | no |
| `tower::load::PendingRequests` | unknown | 0 (—) | 0 | no |
| `tower::load::PendingRequestsDiscover` | unknown | 0 (—) | 0 | no |
| `tower::load::completion::TrackCompletionFuture` | unknown | 0 (—) | 0 | no |
| `tower::load::peak_ewma::Cost` | unknown | 0 (—) | 0 | no |
| `tower::load::peak_ewma::Handle` | unknown | 0 (—) | 0 | no |
| `tower::load::pending_requests::Count` | unknown | 0 (—) | 0 | no |
| `tower::load::pending_requests::Handle` | unknown | 0 (—) | 0 | no |
| `tower::load_shed::LoadShed` | unknown | 0 (—) | 0 | no |
| `tower::load_shed::LoadShedLayer` | unknown | 0 (—) | 0 | no |
| `tower::load_shed::error::Overloaded` | unknown | 0 (—) | 0 | no |
| `tower::load_shed::future::ResponseFuture` | unknown | 0 (—) | 0 | no |
| `tower::make::AsService` | unknown | 0 (—) | 0 | no |
| `tower::make::IntoService` | unknown | 0 (—) | 0 | no |
| `tower::make::Shared` | unknown | 0 (—) | 0 | no |
| `tower::make::future::SharedFuture` | unknown | 0 (—) | 0 | no |
| `tower::ready_cache::ReadyCache` | unknown | 0 (—) | 0 | no |
| `tower::ready_cache::error::Failed` | unknown | 0 (—) | 0 | no |
| `tower::reconnect::Reconnect` | unknown | 0 (—) | 0 | no |
| `tower::reconnect::ResponseFuture` | unknown | 0 (—) | 0 | no |
| `tower::retry::Retry` | unknown | 0 (—) | 0 | no |
| `tower::retry::RetryLayer` | unknown | 0 (—) | 0 | no |
| `tower::retry::backoff::ExponentialBackoff` | unknown | 0 (—) | 0 | no |
| `tower::retry::backoff::ExponentialBackoffMaker` | unknown | 0 (—) | 0 | no |
| `tower::retry::backoff::InvalidBackoff` | unknown | 0 (—) | 0 | no |
| `tower::retry::budget::TpsBudget` | unknown | 0 (—) | 0 | no |
| `tower::retry::future::ResponseFuture` | unknown | 0 (—) | 0 | no |
| `tower::spawn_ready::SpawnReady` | unknown | 0 (—) | 0 | no |
| `tower::spawn_ready::SpawnReadyLayer` | unknown | 0 (—) | 0 | no |
| `tower::spawn_ready::future::ResponseFuture` | unknown | 0 (—) | 0 | no |
| `tower::steer::Steer` | unknown | 0 (—) | 0 | no |
| `tower::timeout::Timeout` | unknown | 0 (—) | 0 | no |
| `tower::timeout::TimeoutLayer` | unknown | 0 (—) | 0 | no |
| `tower::timeout::error::Elapsed` | unknown | 0 (—) | 0 | no |
| `tower::timeout::future::ResponseFuture` | unknown | 0 (—) | 0 | no |
| `tower::util::AndThen` | unknown | 0 (—) | 0 | no |
| `tower::util::AndThenLayer` | unknown | 0 (—) | 0 | no |
| `tower::util::BoxCloneService` | unknown | 0 (—) | 0 | no |
| `tower::util::BoxCloneServiceLayer` | unknown | 0 (—) | 0 | no |
| `tower::util::BoxCloneSyncService` | unknown | 0 (—) | 0 | no |
| `tower::util::BoxCloneSyncServiceLayer` | unknown | 0 (—) | 0 | no |
| `tower::util::BoxLayer` | unknown | 0 (—) | 0 | no |
| `tower::util::BoxService` | unknown | 0 (—) | 0 | no |
| `tower::util::CallAll` | unknown | 0 (—) | 0 | no |
| `tower::util::CallAllUnordered` | unknown | 0 (—) | 0 | no |
| `tower::util::Either` | unknown | 0 (—) | 0 | no |
| `tower::util::FutureService` | unknown | 0 (—) | 0 | no |
| `tower::util::MapErr` | unknown | 0 (—) | 0 | no |
| `tower::util::MapErrLayer` | unknown | 0 (—) | 0 | no |
| `tower::util::MapFuture` | unknown | 0 (—) | 0 | no |
| `tower::util::MapFutureLayer` | unknown | 0 (—) | 0 | no |
| `tower::util::MapRequest` | unknown | 0 (—) | 0 | no |
| `tower::util::MapRequestLayer` | unknown | 0 (—) | 0 | no |
| `tower::util::MapResponse` | unknown | 0 (—) | 0 | no |
| `tower::util::MapResponseLayer` | unknown | 0 (—) | 0 | no |
| `tower::util::MapResult` | unknown | 0 (—) | 0 | no |
| `tower::util::MapResultLayer` | unknown | 0 (—) | 0 | no |
| `tower::util::Oneshot` | unknown | 0 (—) | 0 | no |
| `tower::util::Optional` | unknown | 0 (—) | 0 | no |
| `tower::util::Ready` | unknown | 0 (—) | 0 | no |
| `tower::util::ReadyOneshot` | unknown | 0 (—) | 0 | no |
| `tower::util::ServiceFn` | unknown | 0 (—) | 0 | no |
| `tower::util::Then` | unknown | 0 (—) | 0 | no |
| `tower::util::ThenLayer` | unknown | 0 (—) | 0 | no |
| `tower::util::UnsyncBoxService` | unknown | 0 (—) | 0 | no |
| `tower::util::future::AndThenFuture` | unknown | 0 (—) | 0 | no |
| `tower::util::future::EitherResponseFuture` | unknown | 0 (—) | 0 | no |
| `tower::util::future::MapErrFuture` | unknown | 0 (—) | 0 | no |
| `tower::util::future::MapResponseFuture` | unknown | 0 (—) | 0 | no |
| `tower::util::future::MapResultFuture` | unknown | 0 (—) | 0 | no |
| `tower::util::future::ThenFuture` | unknown | 0 (—) | 0 | no |
| `tower::util::rng::HasherRng` | unknown | 0 (—) | 0 | no |
