# Trenchcoat overlay: tokio

_Paradigm: distinct-name wrappers in elicitation core (`*Select`, hand-written newtypes). Shadow mirrors are tracked separately._

## Summary

| Metric | Count |
|--------|------:|
| Foreign types in inventory | 147 |
| Orphan-blocked (missing serde/schema) | 0 |
| Direct-eligible | 0 |
| With trenchcoat wrapper | 0 |
| With complete trenchcoat | 0 |
| Orphan-blocked & unwrapped | 0 |

## Foreign types

| Foreign type | Effective path | Wrappers | Complete | Orphan-blocked |
|--------------|----------------|----------|--------:|---------------:|
| `tokio::fs::DirBuilder` | unknown | 0 (—) | 0 | no |
| `tokio::fs::DirEntry` | unknown | 0 (—) | 0 | no |
| `tokio::fs::File` | unknown | 0 (—) | 0 | no |
| `tokio::fs::OpenOptions` | unknown | 0 (—) | 0 | no |
| `tokio::fs::ReadDir` | unknown | 0 (—) | 0 | no |
| `tokio::io::BufReader` | unknown | 0 (—) | 0 | no |
| `tokio::io::BufStream` | unknown | 0 (—) | 0 | no |
| `tokio::io::BufWriter` | unknown | 0 (—) | 0 | no |
| `tokio::io::Chain` | unknown | 0 (—) | 0 | no |
| `tokio::io::DuplexStream` | unknown | 0 (—) | 0 | no |
| `tokio::io::Empty` | unknown | 0 (—) | 0 | no |
| `tokio::io::Interest` | unknown | 0 (—) | 0 | no |
| `tokio::io::Join` | unknown | 0 (—) | 0 | no |
| `tokio::io::Lines` | unknown | 0 (—) | 0 | no |
| `tokio::io::ReadBuf` | unknown | 0 (—) | 0 | no |
| `tokio::io::ReadHalf` | unknown | 0 (—) | 0 | no |
| `tokio::io::Ready` | unknown | 0 (—) | 0 | no |
| `tokio::io::Repeat` | unknown | 0 (—) | 0 | no |
| `tokio::io::SimplexStream` | unknown | 0 (—) | 0 | no |
| `tokio::io::Sink` | unknown | 0 (—) | 0 | no |
| `tokio::io::Split` | unknown | 0 (—) | 0 | no |
| `tokio::io::Stderr` | unknown | 0 (—) | 0 | no |
| `tokio::io::Stdin` | unknown | 0 (—) | 0 | no |
| `tokio::io::Stdout` | unknown | 0 (—) | 0 | no |
| `tokio::io::Take` | unknown | 0 (—) | 0 | no |
| `tokio::io::WriteHalf` | unknown | 0 (—) | 0 | no |
| `tokio::io::unix::AsyncFd` | unknown | 0 (—) | 0 | no |
| `tokio::io::unix::AsyncFdReadyGuard` | unknown | 0 (—) | 0 | no |
| `tokio::io::unix::AsyncFdReadyMutGuard` | unknown | 0 (—) | 0 | no |
| `tokio::io::unix::AsyncFdTryNewError` | unknown | 0 (—) | 0 | no |
| `tokio::io::unix::TryIoError` | unknown | 0 (—) | 0 | no |
| `tokio::net::TcpListener` | unknown | 0 (—) | 0 | no |
| `tokio::net::TcpSocket` | unknown | 0 (—) | 0 | no |
| `tokio::net::TcpStream` | unknown | 0 (—) | 0 | no |
| `tokio::net::UdpSocket` | unknown | 0 (—) | 0 | no |
| `tokio::net::UnixListener` | unknown | 0 (—) | 0 | no |
| `tokio::net::UnixSocket` | unknown | 0 (—) | 0 | no |
| `tokio::net::UnixStream` | unknown | 0 (—) | 0 | no |
| `tokio::net::tcp::OwnedReadHalf` | unknown | 0 (—) | 0 | no |
| `tokio::net::tcp::OwnedWriteHalf` | unknown | 0 (—) | 0 | no |
| `tokio::net::tcp::ReadHalf` | unknown | 0 (—) | 0 | no |
| `tokio::net::tcp::ReuniteError` | unknown | 0 (—) | 0 | no |
| `tokio::net::tcp::WriteHalf` | unknown | 0 (—) | 0 | no |
| `tokio::net::unix::OwnedReadHalf` | unknown | 0 (—) | 0 | no |
| `tokio::net::unix::OwnedWriteHalf` | unknown | 0 (—) | 0 | no |
| `tokio::net::unix::ReadHalf` | unknown | 0 (—) | 0 | no |
| `tokio::net::unix::ReuniteError` | unknown | 0 (—) | 0 | no |
| `tokio::net::unix::SocketAddr` | unknown | 0 (—) | 0 | no |
| `tokio::net::unix::UCred` | unknown | 0 (—) | 0 | no |
| `tokio::net::unix::WriteHalf` | unknown | 0 (—) | 0 | no |
| `tokio::net::unix::gid_t` | unknown | 0 (—) | 0 | no |
| `tokio::net::unix::pid_t` | unknown | 0 (—) | 0 | no |
| `tokio::net::unix::pipe::OpenOptions` | unknown | 0 (—) | 0 | no |
| `tokio::net::unix::pipe::Receiver` | unknown | 0 (—) | 0 | no |
| `tokio::net::unix::pipe::Sender` | unknown | 0 (—) | 0 | no |
| `tokio::net::unix::uid_t` | unknown | 0 (—) | 0 | no |
| `tokio::process::Child` | unknown | 0 (—) | 0 | no |
| `tokio::process::ChildStderr` | unknown | 0 (—) | 0 | no |
| `tokio::process::ChildStdin` | unknown | 0 (—) | 0 | no |
| `tokio::process::ChildStdout` | unknown | 0 (—) | 0 | no |
| `tokio::process::Command` | unknown | 0 (—) | 0 | no |
| `tokio::runtime::Builder` | unknown | 0 (—) | 0 | no |
| `tokio::runtime::EnterGuard` | unknown | 0 (—) | 0 | no |
| `tokio::runtime::Handle` | unknown | 0 (—) | 0 | no |
| `tokio::runtime::Id` | unknown | 0 (—) | 0 | no |
| `tokio::runtime::LocalOptions` | unknown | 0 (—) | 0 | no |
| `tokio::runtime::LocalRuntime` | unknown | 0 (—) | 0 | no |
| `tokio::runtime::Runtime` | unknown | 0 (—) | 0 | no |
| `tokio::runtime::RuntimeFlavor` | unknown | 0 (—) | 0 | no |
| `tokio::runtime::RuntimeMetrics` | unknown | 0 (—) | 0 | no |
| `tokio::runtime::TryCurrentError` | unknown | 0 (—) | 0 | no |
| `tokio::signal::unix::Signal` | unknown | 0 (—) | 0 | no |
| `tokio::signal::unix::SignalKind` | unknown | 0 (—) | 0 | no |
| `tokio::sync::AcquireError` | unknown | 0 (—) | 0 | no |
| `tokio::sync::Barrier` | unknown | 0 (—) | 0 | no |
| `tokio::sync::BarrierWaitResult` | unknown | 0 (—) | 0 | no |
| `tokio::sync::MappedMutexGuard` | unknown | 0 (—) | 0 | no |
| `tokio::sync::Mutex` | unknown | 0 (—) | 0 | no |
| `tokio::sync::MutexGuard` | unknown | 0 (—) | 0 | no |
| `tokio::sync::Notify` | unknown | 0 (—) | 0 | no |
| `tokio::sync::OnceCell` | unknown | 0 (—) | 0 | no |
| `tokio::sync::OwnedMappedMutexGuard` | unknown | 0 (—) | 0 | no |
| `tokio::sync::OwnedMutexGuard` | unknown | 0 (—) | 0 | no |
| `tokio::sync::OwnedRwLockMappedWriteGuard` | unknown | 0 (—) | 0 | no |
| `tokio::sync::OwnedRwLockReadGuard` | unknown | 0 (—) | 0 | no |
| `tokio::sync::OwnedRwLockWriteGuard` | unknown | 0 (—) | 0 | no |
| `tokio::sync::OwnedSemaphorePermit` | unknown | 0 (—) | 0 | no |
| `tokio::sync::RwLock` | unknown | 0 (—) | 0 | no |
| `tokio::sync::RwLockMappedWriteGuard` | unknown | 0 (—) | 0 | no |
| `tokio::sync::RwLockReadGuard` | unknown | 0 (—) | 0 | no |
| `tokio::sync::RwLockWriteGuard` | unknown | 0 (—) | 0 | no |
| `tokio::sync::Semaphore` | unknown | 0 (—) | 0 | no |
| `tokio::sync::SemaphorePermit` | unknown | 0 (—) | 0 | no |
| `tokio::sync::SetError` | unknown | 0 (—) | 0 | no |
| `tokio::sync::SetOnce` | unknown | 0 (—) | 0 | no |
| `tokio::sync::SetOnceError` | unknown | 0 (—) | 0 | no |
| `tokio::sync::TryAcquireError` | unknown | 0 (—) | 0 | no |
| `tokio::sync::TryLockError` | unknown | 0 (—) | 0 | no |
| `tokio::sync::broadcast::Receiver` | unknown | 0 (—) | 0 | no |
| `tokio::sync::broadcast::Sender` | unknown | 0 (—) | 0 | no |
| `tokio::sync::broadcast::WeakSender` | unknown | 0 (—) | 0 | no |
| `tokio::sync::broadcast::error::RecvError` | unknown | 0 (—) | 0 | no |
| `tokio::sync::broadcast::error::SendError` | unknown | 0 (—) | 0 | no |
| `tokio::sync::broadcast::error::TryRecvError` | unknown | 0 (—) | 0 | no |
| `tokio::sync::futures::Notified` | unknown | 0 (—) | 0 | no |
| `tokio::sync::futures::OwnedNotified` | unknown | 0 (—) | 0 | no |
| `tokio::sync::mpsc::OwnedPermit` | unknown | 0 (—) | 0 | no |
| `tokio::sync::mpsc::Permit` | unknown | 0 (—) | 0 | no |
| `tokio::sync::mpsc::PermitIterator` | unknown | 0 (—) | 0 | no |
| `tokio::sync::mpsc::Receiver` | unknown | 0 (—) | 0 | no |
| `tokio::sync::mpsc::Sender` | unknown | 0 (—) | 0 | no |
| `tokio::sync::mpsc::UnboundedReceiver` | unknown | 0 (—) | 0 | no |
| `tokio::sync::mpsc::UnboundedSender` | unknown | 0 (—) | 0 | no |
| `tokio::sync::mpsc::WeakSender` | unknown | 0 (—) | 0 | no |
| `tokio::sync::mpsc::WeakUnboundedSender` | unknown | 0 (—) | 0 | no |
| `tokio::sync::mpsc::error::SendError` | unknown | 0 (—) | 0 | no |
| `tokio::sync::mpsc::error::SendTimeoutError` | unknown | 0 (—) | 0 | no |
| `tokio::sync::mpsc::error::TryRecvError` | unknown | 0 (—) | 0 | no |
| `tokio::sync::mpsc::error::TrySendError` | unknown | 0 (—) | 0 | no |
| `tokio::sync::oneshot::Receiver` | unknown | 0 (—) | 0 | no |
| `tokio::sync::oneshot::Sender` | unknown | 0 (—) | 0 | no |
| `tokio::sync::oneshot::error::RecvError` | unknown | 0 (—) | 0 | no |
| `tokio::sync::oneshot::error::TryRecvError` | unknown | 0 (—) | 0 | no |
| `tokio::sync::watch::Receiver` | unknown | 0 (—) | 0 | no |
| `tokio::sync::watch::Ref` | unknown | 0 (—) | 0 | no |
| `tokio::sync::watch::Sender` | unknown | 0 (—) | 0 | no |
| `tokio::sync::watch::error::RecvError` | unknown | 0 (—) | 0 | no |
| `tokio::sync::watch::error::SendError` | unknown | 0 (—) | 0 | no |
| `tokio::task::AbortHandle` | unknown | 0 (—) | 0 | no |
| `tokio::task::Id` | unknown | 0 (—) | 0 | no |
| `tokio::task::JoinError` | unknown | 0 (—) | 0 | no |
| `tokio::task::JoinHandle` | unknown | 0 (—) | 0 | no |
| `tokio::task::JoinSet` | unknown | 0 (—) | 0 | no |
| `tokio::task::LocalEnterGuard` | unknown | 0 (—) | 0 | no |
| `tokio::task::LocalKey` | unknown | 0 (—) | 0 | no |
| `tokio::task::LocalSet` | unknown | 0 (—) | 0 | no |
| `tokio::task::coop::Coop` | unknown | 0 (—) | 0 | no |
| `tokio::task::coop::RestoreOnPending` | unknown | 0 (—) | 0 | no |
| `tokio::task::coop::Unconstrained` | unknown | 0 (—) | 0 | no |
| `tokio::task::futures::TaskLocalFuture` | unknown | 0 (—) | 0 | no |
| `tokio::time::Instant` | unknown | 0 (—) | 0 | no |
| `tokio::time::Interval` | unknown | 0 (—) | 0 | no |
| `tokio::time::MissedTickBehavior` | unknown | 0 (—) | 0 | no |
| `tokio::time::Sleep` | unknown | 0 (—) | 0 | no |
| `tokio::time::Timeout` | unknown | 0 (—) | 0 | no |
| `tokio::time::error::Elapsed` | unknown | 0 (—) | 0 | no |
| `tokio::time::error::Error` | unknown | 0 (—) | 0 | no |
