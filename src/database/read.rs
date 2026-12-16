use std::time::{Duration, Instant};

use actix_web::http::header::{HeaderName, HeaderValue};
use actix_web::web::Data;
use leptos::prelude::use_context;
use leptos_actix::{ResponseOptions, extract};
use surrealdb::{Surreal, engine::remote::ws::Client, types::Error};
use tokio::time::{sleep, timeout};

use super::connection::{ReadFallback, connect};

pub fn record_duration(name: &str, start: Instant) {
    if let Some(options) = use_context::<ResponseOptions>()
        && let Ok(value) = HeaderValue::from_str(&format!("{name};dur={}", start.elapsed().as_millis()))
    {
        options.append_header(HeaderName::from_static("server-timing"), value);
    }
}

// Only idempotent SELECTs. Surreal clones multiplex over the same socket.
// When that socket stalls, race one independent connection shared by all
// workers. Never retry a returned error or wait indefinitely for reconnect.
pub async fn education_read<T>(
    db: &Surreal<Client>,
    query: impl AsyncFn(&Surreal<Client>) -> Result<T, Error>,
) -> anyhow::Result<T> {
    let start = Instant::now();
    let result = bounded_read(
        async { Ok(query(db).await?) },
        async {
            let cell = extract::<Data<ReadFallback>>().await?;
            let db = cell.get_or_try_init(connect).await?;
            record_duration("fallback", start);
            Ok(query(db).await?)
        },
        Duration::from_secs(5),
        Duration::from_secs(12),
    )
    .await;
    record_duration("db", start);
    result
}

pub async fn bounded_read<T>(
    primary: impl Future<Output = anyhow::Result<T>>,
    fallback: impl Future<Output = anyhow::Result<T>>,
    delay: Duration,
    deadline: Duration,
) -> anyhow::Result<T> {
    tokio::pin!(primary);
    timeout(deadline, async {
        tokio::select! {
            biased;
            result = &mut primary => return result,
            _ = sleep(delay) => {}
        }
        tokio::pin!(fallback);
        // A failed fallback connection must not mask a healthy primary.
        tokio::select! {
            result = &mut primary => match result {
                Ok(rows) => Ok(rows),
                Err(error) => fallback.await.or(Err(error)),
            },
            result = &mut fallback => match result {
                Ok(rows) => Ok(rows),
                Err(_) => primary.await,
            },
        }
    })
    .await?
}
