#[cfg(feature = "ssr")]
use std::collections::HashSet;

#[cfg(feature = "ssr")]
use garde::Validate;
use leptos::{
    prelude::ServerFnError,
    server_fn::codec::{DeleteUrl, Json, PatchJson},
    *,
};
#[cfg(feature = "ssr")]
use surrealdb::types::{Geometry, RecordId, ToSql};
#[cfg(feature = "ssr")]
use tracing::{error, info};

#[cfg(feature = "ssr")]
use crate::models::events::EventSummary;
#[cfg(feature = "ssr")]
use crate::models::events::{
    Event, EventRecord, FavoriteAndNearbyEventsQueryResult, UpdatedEventRecord,
};
use crate::models::{
    api_responses::ApiResponse,
    events::{CreateEvent, FetchedEvents, PersonalEvent, UpdatedEvent},
};
#[cfg(feature = "ssr")]
use crate::utils::parsing::parse_record_id;
#[cfg(feature = "ssr")]
use crate::utils::ssr::{ServerResponse, get_authenticated_user_and_context, merge_without_none_fields};
#[cfg(feature = "ssr")]
use crate::utils::user_elevation::is_mosque_admin;

#[server(input = Json, output = Json, prefix = "/mosques/events", endpoint = "add-event")]
pub async fn add_event(create_event: CreateEvent) -> Result<ApiResponse<String>, ServerFnError> {
    let (response_options, db, user) = match get_authenticated_user_and_context::<String>().await {
        Ok(ctx) => ctx,
        Err(error) => return Ok(error),
    };
    let responder = ServerResponse::new(response_options);

    let validation_result = create_event.validate();
    if let Err(err) = validation_result {
        let errors = err
            .iter()
            .map(|(field, msg)| format!("{field}: {msg}"))
            .collect::<Vec<_>>();

        error!(?errors);
        let error =
            responder.unprocessable_entity("Error while validating the event's data".to_string());

        return Ok(error);
    }

    let event_record = match EventRecord::try_from(create_event) {
        Ok(record) => record,
        Err(e) => return Ok(e),
    };

    // Do not create the same event twice: seeding scripts are re-runnable and
    // must not pile up duplicate events (the hosts relation is unique too).
    let existing_event_query =
        "SELECT VALUE id FROM events WHERE mosque = $mosque AND title = $title LIMIT 1";
    let existing_event_result = db
        .query(existing_event_query)
        .bind(("mosque", event_record.mosque.clone()))
        .bind(("title", event_record.title.clone()))
        .await;
    match existing_event_result {
        Ok(mut res) => match res.take::<Option<RecordId>>(0) {
            Ok(Some(existing_id)) => {
                info!(
                    "Event '{}' already exists as {}, nothing to create",
                    event_record.title,
                    existing_id.to_sql()
                );
                return Ok(responder.ok(format!(
                    "Event '{}' already exists ({}), no duplicate created",
                    event_record.title,
                    existing_id.to_sql()
                )));
            }
            Ok(None) => {}
            Err(e) => {
                error!(?e, "Failed to check whether the event already exists");
                return Ok(responder.internal_server_error(
                    "Failed to check the event list due to database error".to_string(),
                ));
            }
        },
        Err(e) => {
            error!(?e, "Failed to check whether the event already exists");
            return Ok(responder.internal_server_error(
                "Failed to check the event list due to database error".to_string(),
            ));
        }
    }

    let create_event_transaction = r#"
        BEGIN TRANSACTION;
        LET $event = (CREATE ONLY events CONTENT $event_data);
        RELATE ($event.mosque) -> hosts -> $event SET created_by = $user_id;
        COMMIT TRANSACTION;
    "#;

    let transaction_result = db
        .query(create_event_transaction)
        .bind(("event_data", event_record))
        .bind(("user_id", user.id))
        .await;

    match transaction_result {
        Ok(result) => {
            if let Err(err) = result.check() {
                return Ok(responder.internal_server_error(format!(
                    "Some db error occured during the transaction: {err}"
                )));
            }
        }

        Err(err) => {
            return Ok(responder.internal_server_error(format!(
                "Some db error occured while executing the transaction: {err}"
            )));
        }
    }

    Ok(responder.created("Successfully created the event record Alhadulillah!".to_string()))
}

#[server(input = PatchJson, output = Json, prefix = "/mosques/events", endpoint = "/update-event")]
pub async fn update_event(
    event_id: String,
    updated_event: UpdatedEvent,
) -> Result<ApiResponse<String>, ServerFnError> {
    let (response_options, db, _user) = match get_authenticated_user_and_context::<String>().await {
        Ok(ctx) => ctx,
        Err(err) => return Ok(err),
    };

    let responder = ServerResponse::new(response_options);

    let event_id: RecordId = match parse_record_id(&event_id, "event_id") {
        Ok(id) => id,
        Err(e) => return Ok(e),
    };

    let validation_result = updated_event.validate();
    if let Err(err) = validation_result {
        let errors = err
            .iter()
            .map(|(field, msg)| format!("{field}: {msg}"))
            .collect::<Vec<_>>();

        error!(?errors);
        let error =
            responder.unprocessable_entity("Error while validating the event's data".to_string());

        return Ok(error);
    }

    let updated_event_record = match UpdatedEventRecord::try_from(updated_event) {
        Ok(record) => record,
        Err(e) => return Ok(e),
    };

    // SurrealValue serializes `None` fields as `Value::None`, which would be
    // coerced into the underlying `TYPE string`/`datetime` columns during
    // MERGE. Drop them so only the provided fields are updated.
    let updated_event_value = merge_without_none_fields(updated_event_record);

    let update_event_transaction = r#"
        BEGIN TRANSACTION;
        LET $event = (UPDATE ONLY $event_id MERGE $updated_event);
        IF $event != NONE {
            UPDATE hosts SET updated_at = time::now() WHERE out = $event_id;
        };
        COMMIT TRANSACTION;
        RETURN $event;
    "#;

    let transaction_result = db
        .query(update_event_transaction)
        .bind(("event_id", event_id))
        .bind(("updated_event", updated_event_value))
        .await;

    match transaction_result {
        Ok(result) => {
            let mut result = match result.check() {
                Ok(r) => r,
                Err(err) => {
                    return Ok(responder.internal_server_error(format!(
                        "Some db error occured during the transaction: {err}"
                    )));
                }
            };

            // Statement indices count BEGIN/COMMIT in SurrealDB 3, so the
            // final `RETURN $event` is the last statement of the transaction.
            let event: Option<Event> = match result.take(result.num_statements() - 1) {
                Ok(event) => event,
                Err(err) => {
                    return Ok(responder.internal_server_error(format!(
                        "Some db error occured while fetching the updated event: {err}"
                    )));
                }
            };

            if event.is_none() {
                return Ok(responder.not_found("No event found with the provided ID".to_string()));
            }
        }

        Err(err) => {
            return Ok(responder.internal_server_error(format!(
                "Some db error occured while executing the transaction: {err}"
            )));
        }
    }

    Ok(responder.ok("successfully updated the event record".to_string()))
}

#[server(input = Json, output = Json, prefix = "/mosques/events", endpoint = "/fetch-users-favorite-mosques-events")]
pub async fn fetch_users_favorite_mosques_events(
    lat: Option<f64>,
    lon: Option<f64>,
) -> Result<ApiResponse<Vec<PersonalEvent>>, ServerFnError> {
    let (response_options, db, user) = match get_authenticated_user_and_context::<Vec<PersonalEvent>>().await {
        Ok(ctx) => ctx,
        Err(err) => return Ok(err),
    };
    let responder = ServerResponse::new(response_options);

    let has_coords = lat.is_some() && lon.is_some();
    let point = lat.zip(lon).map(|(lat, lon)| Geometry::Point((lon, lat).into()));

    // Favorite-mosque events (and RSVPs) are always fetched; nearby events are
    // only fetched when the user's coordinates are available.
    let events_and_rsvp_query = if has_coords {
        r#"
        BEGIN TRANSACTION;
        LET $favorite_events = (
            SELECT VALUE {
                id: type::string(id),
                title: title,
                description: description,
                category: category,
                date: type::string(date),
                speaker: speaker,
                mosque_name: mosque.name
            }
            FROM $user_id->favorited->mosques->hosts->events
        );

        LET $attending_events = (
            SELECT VALUE type::string(out)
            FROM attending
            WHERE in = $user_id
        );

        LET $nearby_mosques = (
            SELECT VALUE id
            FROM mosques
            WHERE geo::distance(location, $point) < $radius
        );

        LET $nearby_events = (
            SELECT VALUE {
                id: type::string(id),
                title: title,
                description: description,
                category: category,
                date: type::string(date),
                speaker: speaker,
                mosque_name: mosque.name
            }
            FROM events
            WHERE mosque IN $nearby_mosques
        );
        COMMIT TRANSACTION;

        RETURN {
            favorite_events: $favorite_events,
            attending_events: $attending_events,
            nearby_events: $nearby_events
        };
    "#
    } else {
        r#"
        BEGIN TRANSACTION;
        LET $favorite_events = (
            SELECT VALUE {
                id: type::string(id),
                title: title,
                description: description,
                category: category,
                date: type::string(date),
                speaker: speaker,
                mosque_name: mosque.name
            }
            FROM $user_id->favorited->mosques->hosts->events
        );

        LET $attending_events = (
            SELECT VALUE type::string(out)
            FROM attending
            WHERE in = $user_id
        );

        LET $nearby_mosques = [];
        LET $nearby_events = [];
        COMMIT TRANSACTION;

        RETURN {
            favorite_events: $favorite_events,
            attending_events: $attending_events,
            nearby_events: $nearby_events
        };
    "#
    };

    let mut events_and_rsvp_query = db.query(events_and_rsvp_query);
    events_and_rsvp_query = events_and_rsvp_query.bind(("user_id", user.id.clone()));

    if let Some(point) = point {
        events_and_rsvp_query = events_and_rsvp_query.bind(("point", point));
    }
    events_and_rsvp_query = events_and_rsvp_query.bind(("radius", 5000_i64));

    let mut db_response = match events_and_rsvp_query.await {
        Ok(response) => response,
        Err(err) => {
            return Ok(responder.internal_server_error(format!("Some db error occured: {err}")));
        }
    };

    db_response = match db_response.check() {
        Ok(response) => response,
        Err(err) => {
            return Ok(responder.internal_server_error(format!(
                "Some db error occured during the transaction: {err}"
            )));
        }
    };

    // Statement indices count BEGIN/COMMIT in SurrealDB 3, so the final
    // `RETURN { ... }` is the last statement of the transaction.
    let last_statement = db_response.num_statements() - 1;
    let events_and_attendance =
        match db_response.take::<Option<FavoriteAndNearbyEventsQueryResult>>(last_statement) {
            Ok(Some(events_and_attendance)) => events_and_attendance,
            Ok(None) => {
                return Ok(responder.internal_server_error(
                    "No event data was returned from the transaction".to_string(),
                ));
            }
            Err(err) => {
                return Ok(responder.internal_server_error(format!("Some db error occured: {err}")));
            }
        };

    let rsvp_set: HashSet<String> = events_and_attendance.attending_events.into_iter().collect();
    let mut seen_event_ids = HashSet::new();

    let personal_events: Vec<PersonalEvent> = events_and_attendance
        .favorite_events
        .into_iter()
        .chain(events_and_attendance.nearby_events)
        .filter_map(|event| {
            let event_id = event.id.clone();
            if !seen_event_ids.insert(event_id.clone()) {
                return None;
            }

            let is_attending = rsvp_set.contains(&event_id);
            Some(PersonalEvent::new(event, is_attending))
        })
        .collect();

    Ok(responder.ok(personal_events))
}

#[server(input = Json, output = Json, prefix = "/mosques/events", endpoint = "/fetch-mosque-events")]
pub async fn fetch_mosque_events(
    mosque_id: String,
) -> Result<ApiResponse<FetchedEvents>, ServerFnError> {
    let (response_options, db, user) = match get_authenticated_user_and_context::<FetchedEvents>().await {
        Ok(ctx) => ctx,
        Err(e) => return Ok(e),
    };

    let responder = ServerResponse::new(response_options);

    let mosque_id: RecordId = match parse_record_id(&mosque_id, "mosque_id") {
        Ok(id) => id,
        Err(e) => return Ok(e),
    };

    let is_admin = is_mosque_admin(&user.id, &mosque_id, &db).await.is_ok();

    if is_admin {
        let query = r#"
            SELECT 
                {
                    id: type::string(id),
                    title: title,
                    description: description,
                    category: category,
                    date: type::string(date),
                    speaker: speaker,
                    mosque_name: mosque.name
                } AS event,

                array::len(<-attending)
                AS rsvp_count

            FROM $mosque_id->hosts->events
        "#;

        let query_result = db.query(query).bind(("mosque_id", mosque_id)).await;

        let events: Vec<EventSummary> = match query_result {
            Ok(mut response) => response.take(0).unwrap_or_default(),
            Err(err) => {
                return Ok(responder.internal_server_error(format!("Some db error occured: {err}")));
            }
        };

        Ok(responder.ok(FetchedEvents::Summary(events)))
    } else {
        let query = r#"
            SELECT 
                {
                    id: type::string(id),
                    title: title,
                    description: description,
                    category: category,
                    date: type::string(date),
                    speaker: speaker,
                    mosque_name: mosque.name
                } AS event,

                ($user_id IN (<-attending).in)
                AS rsvp

            FROM $mosque_id->hosts->events
        "#;

        let query_result = db
            .query(query)
            .bind(("mosque_id", mosque_id))
            .bind(("user_id", user.id))
            .await;

        let events: Vec<PersonalEvent> = match query_result {
            Ok(mut response) => response.take(0).unwrap_or_default(),
            Err(err) => {
                return Ok(responder.internal_server_error(format!("Some db error occured: {err}")));
            }
        };

        Ok(responder.ok(FetchedEvents::Personal(events)))
    }
}

#[server(input = DeleteUrl, output = Json, prefix = "/mosques/events", endpoint = "/delete/")]
pub async fn delete_event(event_id: String) -> Result<ApiResponse<String>, ServerFnError> {
    tracing::info!(?event_id, "delete_event called with event_id");

    let (response_options, db, _user) = match get_authenticated_user_and_context::<String>().await {
        Ok(ctx) => ctx,
        Err(err) => return Ok(err),
    };

    let responder = ServerResponse::new(response_options);

    let event_id: RecordId = match parse_record_id(&event_id, "event_id") {
        Ok(id) => id,
        Err(e) => return Ok(e),
    };

    let delete_event_transaction = r#"
        BEGIN TRANSACTION;
        DELETE hosts WHERE out = $event_id;
        DELETE attending WHERE out = $event_id;
        LET $deleted = (DELETE ONLY $event_id RETURN BEFORE);
        COMMIT TRANSACTION;
        RETURN $deleted;
    "#;

    let transaction_result = db
        .query(delete_event_transaction)
        .bind(("event_id", event_id))
        .await;

    match transaction_result {
        Ok(result) => {
            let mut result = match result.check() {
                Ok(r) => r,
                Err(err) => {
                    return Ok(responder.internal_server_error(format!(
                        "Some db error occured during the transaction: {err}"
                    )));
                }
            };

            // Statement indices count BEGIN/COMMIT in SurrealDB 3, so the
            // final `RETURN $deleted` is the last statement of the transaction.
            let event: Option<Event> = match result.take(result.num_statements() - 1) {
                Ok(event) => event,
                Err(err) => {
                    return Ok(responder.internal_server_error(format!(
                        "Some db error occured while fetching the deleted event: {err}"
                    )));
                }
            };

            if event.is_none() {
                return Ok(responder.not_found("No event found with the provided ID".to_string()));
            }
        }

        Err(err) => {
            return Ok(responder.internal_server_error(format!(
                "Some db error occured while executing the transaction: {err}"
            )));
        }
    }

    Ok(responder.ok("Successfully deleted the event record".to_string()))
}
