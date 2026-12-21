use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

use tokio::sync::Mutex;

/// In-process cache for education reads.
///
/// SurrealDB is a remote WebSocket service, so every uncached read costs a
/// network round trip (and, when the primary socket stalls, can wait on the
/// read-fallback race in [`crate::database::read::education_read`]). Public
/// catalog data changes only when an educator publishes, so serving it from
/// memory with short TTLs removes the database from almost every /learn
/// request. Loads for the same key are serialized through a per-key lock so
/// a cold cache triggers exactly one database query; loads for different
/// keys still run in parallel.
///
/// Loaders return `Ok(None)` for "nothing cacheable" (e.g. not found); those
/// results are returned to the caller but never stored.
struct ErasedEntry {
    expires: Instant,
    value: Box<dyn Any + Send + Sync>,
}

fn entries() -> &'static Mutex<HashMap<(TypeId, String), ErasedEntry>> {
    static ENTRIES: OnceLock<Mutex<HashMap<(TypeId, String), ErasedEntry>>> = OnceLock::new();
    ENTRIES.get_or_init(|| Mutex::new(HashMap::new()))
}

fn loader_locks() -> &'static Mutex<HashMap<(TypeId, String), Arc<Mutex<()>>>> {
    static LOCKS: OnceLock<Mutex<HashMap<(TypeId, String), Arc<Mutex<()>>>>> = OnceLock::new();
    LOCKS.get_or_init(|| Mutex::new(HashMap::new()))
}

async fn fresh_value<T: Clone + Send + Sync + 'static>(key: &str) -> Option<T> {
    let entries = entries().lock().await;
    let entry = entries.get(&(TypeId::of::<T>(), key.to_string()))?;
    if entry.expires <= Instant::now() {
        return None;
    }
    entry.value.downcast_ref::<T>().cloned()
}

async fn store<T: Send + Sync + 'static>(key: &str, ttl: Duration, value: T) {
    let mut entries = entries().lock().await;
    entries.insert(
        (TypeId::of::<T>(), key.to_string()),
        ErasedEntry {
            expires: Instant::now() + ttl,
            value: Box::new(value),
        },
    );
}

async fn loader_lock<T: 'static>(key: &str) -> Arc<Mutex<()>> {
    let mut locks = loader_locks().lock().await;
    locks
        .entry((TypeId::of::<T>(), key.to_string()))
        .or_insert_with(|| Arc::new(Mutex::new(())))
        .clone()
}

pub async fn cached<T, F>(key: &str, ttl: Duration, loader: F) -> anyhow::Result<Option<T>>
where
    T: Clone + Send + Sync + 'static,
    F: std::future::Future<Output = anyhow::Result<Option<T>>>,
{
    if let Some(value) = fresh_value::<T>(key).await {
        return Ok(Some(value));
    }

    let lock = loader_lock::<T>(key).await;
    let _guard = lock.lock().await;
    if let Some(value) = fresh_value::<T>(key).await {
        return Ok(Some(value));
    }

    let value = loader.await?;
    if let Some(value) = &value {
        store(key, ttl, value.clone()).await;
    }
    Ok(value)
}

/// Store a value already loaded by the caller (probe-then-put for callers
/// whose loading code has its own error mapping).
pub async fn put<T: Clone + Send + Sync + 'static>(key: &str, ttl: Duration, value: T) {
    store(key, ttl, value).await;
}

pub async fn invalidate_prefix<T: Clone + Send + Sync + 'static>(prefix: &str) {
    let mut entries = entries().lock().await;
    let type_id = TypeId::of::<T>();
    entries.retain(|(id, key), _| *id != type_id || !key.starts_with(prefix));
}
