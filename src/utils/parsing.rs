#[cfg(feature = "ssr")]
use crate::models::api_responses::ApiResponse;

#[cfg(feature = "ssr")]
use actix_web::http::StatusCode;
#[cfg(feature = "ssr")]
use leptos::prelude::expect_context;
#[cfg(feature = "ssr")]
use leptos_actix::ResponseOptions;
#[cfg(feature = "ssr")]
use surrealdb::types::RecordId;

/// Parses a `table:key` record id, keeping bare numeric keys numeric.
///
/// `RecordId::parse_simple` always produces a string key, but records created
/// with numeric ids — such as the Overpass ids used for mosques — are stored
/// with a number key, and in SurrealDB 3.x `mosques:123` and `mosques:'123'`
/// are two different records. A bare integer key is therefore parsed as a
/// number, matching how SurrealQL parses the same literal. `ToSql` writes
/// numeric-looking string keys backtick-quoted, so genuine string keys still
/// round-trip as strings.
#[cfg(feature = "ssr")]
fn parse_record_id_strict(id: &str) -> anyhow::Result<RecordId> {
    if !id.starts_with('`')
        && let Some((table, key)) = id.split_once(':')
        && !key.starts_with('`')
        && let Ok(number) = key.parse::<i64>()
    {
        return Ok(RecordId::new(table, number));
    }

    RecordId::parse_simple(id)
}

#[cfg(feature = "ssr")]
pub fn parse_record_id<T>(id: &str, field_name: &str) -> Result<RecordId, ApiResponse<T>> {
    parse_record_id_strict(id).map_err(|e| {
        tracing::error!(?e, "Failed to parse {}", field_name);

        let response_options = expect_context::<ResponseOptions>();
        response_options.set_status(StatusCode::BAD_REQUEST);

        ApiResponse::error(format!("Failed to parse {}", field_name))
    })
}
