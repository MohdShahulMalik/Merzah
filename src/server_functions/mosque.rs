#[cfg(feature = "ssr")]
use crate::{
    errors::user_elevation::UserElevationError,
    utils::{
        mosque::{enrich_mosques_with_contacts, generate_mosque_record_id},
        parsing::parse_record_id,
        ssr::{ServerResponse, get_authenticated_user_and_context, get_server_context},
        user_elevation::elevate_user,
        user_elevation::is_mosque_admin,
    },
};
use leptos::{
    prelude::ServerFnError,
    server_fn::codec::{DeleteUrl, GetUrl, Json, PatchJson},
    *,
};

use crate::models::{
    api_responses::{ApiResponse, MixedMosqueResponse},
    mosque::{NewMosque, PrayerTimesUpdate},
};
#[cfg(feature = "ssr")]
use crate::models::api_responses::MosqueResponse;

#[cfg(feature = "ssr")]
use crate::models::mosque::{
    MosqueFromOverpass, MosqueInsert, MosqueSearchResult, OverpassResponse,
};
#[cfg(feature = "ssr")]
use crate::utils::mosque::parse_overpass_mosques;
#[cfg(feature = "ssr")]
use garde::Validate;
#[cfg(feature = "ssr")]
use surrealdb::types::{Geometry, RecordId, ToSql};
#[cfg(feature = "ssr")]
use tracing::{error, info};

#[server(input = Json, output = Json, prefix = "/mosques", endpoint = "add-mosque")]
pub async fn add_mosque(mosque: NewMosque) -> Result<ApiResponse<String>, ServerFnError> {
    let (response_options, db, user) = match get_authenticated_user_and_context::<String>().await {
        Ok(ctx) => ctx,
        Err(e) => return Ok(e),
    };
    let responder = ServerResponse::new(response_options);

    // Only an app admin is allowed to approve the addition of a new mosque.
    if !user.is_app_admin() {
        error!(
            "Unauthorized attempt to add a mosque by the user {}",
            user.id.to_sql()
        );
        return Ok(responder.unauthorized(
            "Only app admins can approve the addition of a new mosque".to_string(),
        ));
    }

    if let Err(err) = mosque.validate() {
        let errors = err
            .iter()
            .map(|(field, msg)| format!("{field}: {msg}"))
            .collect::<Vec<_>>();

        error!(?errors);
        return Ok(
            responder.unprocessable_entity("Error while validating the mosque's data".to_string())
        );
    }

    let mosque_id = generate_mosque_record_id();

    // Do not create a second record for a mosque that is already stored:
    // seeding scripts are re-runnable and must not pile up duplicates.
    let existing_query = "SELECT VALUE id FROM mosques WHERE name = $name LIMIT 1";
    let existing_result = db
        .query(existing_query)
        .bind(("name", mosque.name.clone()))
        .await;
    match existing_result {
        Ok(mut res) => match res.take::<Option<RecordId>>(0) {
            Ok(Some(existing_id)) => {
                info!(
                    "Mosque '{}' already exists as {}, nothing to create",
                    mosque.name,
                    existing_id.to_sql()
                );
                return Ok(responder.ok(format!(
                    "Mosque '{}' already exists ({}), no duplicate created",
                    mosque.name,
                    existing_id.to_sql()
                )));
            }
            Ok(None) => {}
            Err(e) => {
                error!(?e, "Failed to check whether the mosque already exists");
                return Ok(responder.internal_server_error(
                    "Failed to check the mosque list due to database error".to_string(),
                ));
            }
        },
        Err(e) => {
            error!(?e, "Failed to check whether the mosque already exists");
            return Ok(responder.internal_server_error(
                "Failed to check the mosque list due to database error".to_string(),
            ));
        }
    }

    let mosque_record = MosqueInsert::new(
        mosque_id.clone(),
        Some(mosque.name),
        Geometry::Point((mosque.lon, mosque.lat).into()),
        mosque.street,
        mosque.city,
        mosque.cover_img,
    );

    let insert_query = "INSERT INTO mosques $mosque";

    match db.query(insert_query).bind(("mosque", mosque_record)).await {
        Ok(result) => {
            if let Err(e) = result.check() {
                error!(?e, "Failed to add the mosque to the db");
                return Ok(responder.internal_server_error(
                    "Failed to add the mosque due to database error".to_string(),
                ));
            }
        }
        Err(e) => {
            error!(?e, "Failed to add the mosque to the db");
            return Ok(responder.internal_server_error(
                "Failed to add the mosque due to database error".to_string(),
            ));
        }
    }

    Ok(responder.created(mosque_id.to_sql()))
}

#[server(input=Json, output=Json, prefix = "/mosques", endpoint = "add-mosque-of-region")]
pub async fn add_mosques_of_region(
    south: f64,
    west: f64,
    north: f64,
    east: f64,
) -> Result<ApiResponse<String>, ServerFnError> {
    let (response_options, db, user) = match get_authenticated_user_and_context::<String>().await {
        Ok(ctx) => ctx,
        Err(e) => return Ok(e),
    };
    let responder = ServerResponse::new(response_options);

    if !user.is_app_admin() && !user.is_mosque_supervisor() {
        error!(
            "Unauthorized attempt to add mosques of region by user {}",
            user.id.to_sql()
        );
        return Ok(responder.unauthorized("Only app admins can add mosques of region".to_string()));
    }

    let query = format!(
        r#"[out:json][timeout:30];
        (
            node["amenity"="place_of_worship"]["religion"="muslim"]({},{},{},{});
            way["amenity"="place_of_worship"]["religion"="muslim"]({},{},{},{});
        );
        out center;"#,
        south, west, north, east, south, west, north, east
    );

    // Only use mirrors that carry worldwide OSM data. Some Overpass instances
    // (e.g. overpass.osm.ch) only serve data for their own country and answer
    // with an empty element list for every other region, which used to be
    // reported as "Added 0 mosques" instead of falling through to the next
    // mirror.
    let endpoints = [
        "https://overpass-api.de/api/interpreter",
        "https://overpass.kumi.systems/api/interpreter",
        "https://maps.mail.ru/osm/tools/overpass/api/interpreter",
        "https://overpass.nchc.org.tw/api/interpreter",
        "https://overpass.private.coffee/api/interpreter",
    ];

    let client = match reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(45))
        // overpass-api.de rejects requests without a user agent with a 406
        .user_agent(concat!("merzah/", env!("CARGO_PKG_VERSION")))
        .build()
    {
        Ok(client) => client,
        Err(e) => {
            error!(?e, "Failed to build reqwest client");
            return Ok(responder.internal_server_error(
                "Failed to fetch mosques for the region".to_string(),
            ));
        }
    };

    let mut mosques: Vec<MosqueFromOverpass> = Vec::new();
    let mut last_error: Option<String> = None;
    // Tracks whether at least one mirror answered with a parsable response. An
    // empty answer from a working mirror means the region really has no mosques
    // tagged in OSM, whereas no answer at all means the lookup failed.
    let mut got_parsable_response = false;

    for endpoint in endpoints {
        let mut attempts = 0;
        let max_attempts = 2;

        while attempts < max_attempts {
            attempts += 1;
            match client.post(endpoint).body(query.clone()).send().await {
                Ok(res) => {
                    if !res.status().is_success() {
                        let status = res.status();
                        let body = res
                            .text()
                            .await
                            .unwrap_or_else(|_| "Could not read error body".to_string());
                        let err_msg =
                            format!("Endpoint {} returned {}, body: {}", endpoint, status, body);

                        error!("{}", err_msg);
                        last_error = Some(err_msg);
                        if status.is_server_error() && attempts < max_attempts {
                            tokio::time::sleep(std::time::Duration::from_secs(1)).await;
                            continue;
                        }
                        break; // Try next endpoint
                    }

                    let data: OverpassResponse = match res.json().await {
                        Ok(data) => data,
                        Err(e) => {
                            let err_msg = format!(
                                "Failed to parse Overpass API response from {}: {}",
                                endpoint, e
                            );
                            error!("{}", err_msg);
                            last_error = Some(err_msg);
                            break; // Try next endpoint
                        }
                    };

                    got_parsable_response = true;
                    let parsed = parse_overpass_mosques(data);
                    if parsed.is_empty() {
                        let err_msg = format!(
                            "Endpoint {} returned no mosques for the region, trying next endpoint",
                            endpoint
                        );
                        error!("{}", err_msg);
                        last_error = Some(err_msg);
                        break; // Try next endpoint
                    }

                    info!(
                        "Fetched {} mosques for the region from {}",
                        parsed.len(),
                        endpoint
                    );
                    mosques = parsed;
                    break;
                }
                Err(e) => {
                    let err_msg = format!("Endpoint {} failed: {}", endpoint, e);
                    error!("{}", err_msg);

                    last_error = Some(err_msg);
                    if attempts < max_attempts {
                        tokio::time::sleep(std::time::Duration::from_secs(1)).await;
                        continue;
                    }
                    break; // Try next endpoint
                }
            }
        }

        if !mosques.is_empty() {
            break;
        }
    }

    if mosques.is_empty() && !got_parsable_response {
        return Ok(responder.internal_server_error(format!(
            "All Overpass API endpoints failed. Last error: {}",
            last_error.unwrap_or_else(|| "unknown error".to_string())
        )));
    }

    let num_mosques = mosques.len();

    if mosques.is_empty() {
        return Ok(responder.ok(format!(
            "Added {} mosques for the region {} {} {} {} successfully",
            num_mosques, south, west, north, east
        )));
    }

    // Skip mosques that are already stored so re-running the seeding script
    // does not create duplicates.
    let existing_names_query = "SELECT VALUE name FROM mosques WHERE name != NONE";
    let existing_names: std::collections::HashSet<String> = match db
        .query(existing_names_query)
        .await
    {
        Ok(mut res) => match res.take::<Vec<Option<String>>>(0) {
            Ok(rows) => rows
                .into_iter()
                .flatten()
                .map(|name| name.trim().to_lowercase())
                .collect(),
            Err(e) => {
                error!(?e, "Failed to read the existing mosque names");
                return Ok(responder.internal_server_error(
                    "Failed to read the mosque list due to database error".to_string(),
                ));
            }
        },
        Err(e) => {
            error!(?e, "Failed to read the existing mosque names");
            return Ok(responder.internal_server_error(
                "Failed to read the mosque list due to database error".to_string(),
            ));
        }
    };

    let total_fetched = mosques.len();
    let mut skipped = 0usize;
    mosques.retain(|mosque| match mosque.name.as_ref() {
        Some(name) => {
            let key = name.trim().to_lowercase();
            if existing_names.contains(&key) {
                skipped += 1;
                false
            } else {
                true
            }
        }
        None => true,
    });

    let num_mosques = mosques.len();

    if mosques.is_empty() {
        return Ok(responder.ok(format!(
            "No new mosques for the region {} {} {} {}: {} already existed",
            south, west, north, east, skipped
        )));
    }

    let insert_query = "INSERT INTO mosques $mosques";

    match db.query(insert_query).bind(("mosques", mosques)).await {
        Ok(_) => (),
        Err(e) => {
            error!(?e, "Failed to insert mosques of region into db");
            return Ok(responder.internal_server_error(
                "Failed to add mosques for the region due to database error".to_string(),
            ));
        }
    }

    Ok(responder.ok(format!(
        "Added {} mosques for the region {} {} {} {} successfully ({} already existed, {} fetched)",
        num_mosques, south, west, north, east, skipped, total_fetched
    )))
}

#[server(input = Json, output = Json, prefix = "/mosques", endpoint = "fetch-mosques-for-location")]
pub async fn fetch_mosques_for_location(
    lat: f64,
    lon: f64,
    single_closest: bool,
) -> Result<ApiResponse<MixedMosqueResponse>, ServerFnError> {
    let (response_option, db) = match get_server_context::<MixedMosqueResponse>().await {
        Ok(ctx) => ctx,
        Err(e) => {
            return Ok(ApiResponse {
                data: None,
                error: e.error,
            });
        }
    };

    let responder = ServerResponse::new(response_option);
    let point = Geometry::Point((lon, lat).into());

    if single_closest {
        let query = r#"
            SELECT *, geo::distance(location, $point) AS distance FROM mosques
            ORDER BY distance ASC
            LIMIT 1
            FETCH imam, muazzin
        "#;
        let nearby_mosque_response_result = db.query(query).bind(("point", point)).await;

        let nearby_mosque_response = match nearby_mosque_response_result {
            Ok(mut res) => res.take(0),
            Err(e) => {
                error!(
                    ?e,
                    "Some db error occured while quering for the closest mosque"
                );
                return Ok(responder.internal_server_error::<MixedMosqueResponse>(
                    "DB error occured while getting the closest mosque".to_string(),
                ));
            }
        };

        let nearby_mosque: MosqueSearchResult = match nearby_mosque_response {
            Ok(Some(mosque)) => mosque,
            Ok(None) => {
                return Ok(responder.not_found::<MixedMosqueResponse>(
                    "No mosques found in the database".to_string(),
                ));
            }
            Err(e) => {
                error!(?e, "No mosques found in the database");
                return Ok(responder.not_found::<MixedMosqueResponse>(
                    "No mosques found in the database".to_string(),
                ));
            }
        };

        let mosque_responses_result =
            enrich_mosques_with_contacts(vec![nearby_mosque], &db).await;

        let mosque_responses: Vec<MosqueResponse> = match mosque_responses_result {
            Ok(mosques) => mosques,
            Err(e) => {
                error!(
                    ?e,
                    "Unable to enrich the closest mosque with contacts"
                );
                return Ok(responder.internal_server_error::<MixedMosqueResponse>(
                    "Unable to create enriched mosque data with contacts".to_string(),
                ));
            }
        };

        let single_mosque: MosqueResponse = match mosque_responses.into_iter().next() {
            Some(mosque) => mosque,
            None => {
                return Ok(responder.not_found::<MixedMosqueResponse>(
                    "No mosques found in the database".to_string(),
                ));
            }
        };

        return Ok(
            responder.ok::<MixedMosqueResponse>(MixedMosqueResponse::SingleMosque(single_mosque)),
        );
    }

    let radius_in_meters = 5000;
    let query = r#"
        SELECT *, geo::distance(location, $point) AS distance FROM mosques
        WHERE geo::distance(location, $point) < $radius
        ORDER BY distance ASC
        FETCH imam, muazzin
    "#;
    let mut response = match db
        .query(query)
        .bind(("point", point))
        .bind(("radius", radius_in_meters))
        .await
    {
        Ok(res) => res,
        Err(e) => {
            error!(
                ?e,
                "Some db error occured while quering for nearby mosques"
            );
            return Ok(responder.internal_server_error::<MixedMosqueResponse>(
                "DB error occured while getting nearby mosques".to_string(),
            ));
        }
    };

    let mosques: Vec<MosqueSearchResult> = match response.take(0) {
        Ok(mosques) => mosques,
        Err(e) => {
            error!(?e, "Failed to parse nearby mosques from db response");
            return Ok(responder.internal_server_error::<MixedMosqueResponse>(
                "DB error occured while getting nearby mosques".to_string(),
            ));
        }
    };

    let mosque_responses: Vec<MosqueResponse> =
        match enrich_mosques_with_contacts(mosques, &db).await {
            Ok(mosques) => mosques,
            Err(e) => {
                error!(?e, "Unable to enrich nearby mosques with contacts");
                return Ok(responder.internal_server_error::<MixedMosqueResponse>(
                    "Unable to create enriched mosque data with contacts".to_string(),
                ));
            }
        };

    Ok(responder.ok::<MixedMosqueResponse>(MixedMosqueResponse::MosquesVec(mosque_responses)))
}

#[server(input = PatchJson, output = Json, prefix = "/mosques", endpoint = "update-adhan-jamat-times")]
pub async fn update_adhan_jamat_times(
    mosque_id: String,
    prayer_times: PrayerTimesUpdate,
) -> Result<ApiResponse<String>, ServerFnError> {
    let (response_options, db, mosque_admin) =
        match get_authenticated_user_and_context::<String>().await {
            Ok(ctx) => ctx,
            Err(e) => return Ok(e),
        };
    let responder = ServerResponse::new(response_options);

    let mosque_id: RecordId = match parse_record_id(&mosque_id, "mosque_id") {
        Ok(id) => id,
        Err(e) => return Ok(e),
    };

    if !mosque_admin.is_app_admin()
        && let Err(e) = is_mosque_admin(&mosque_admin.id, &mosque_id, &db).await
    {
        let response = match e {
            UserElevationError::Unauthorized => {
                let msg = "The user trying to update mosque info is not an admin of that mosque"
                    .to_string();
                error!("{}", msg);
                responder.unauthorized(msg)
            }
            _ => {
                let msg = "Failed to verify admin permissions".to_string();
                error!("{}", msg);
                responder.internal_server_error(msg)
            }
        };
        return Ok(response);
    }

    match db
        .query("UPDATE $mosque_id SET adhan_times = $adhan, jamat_times = $jamat")
        .bind(("mosque_id", mosque_id))
        .bind(("adhan", prayer_times.adhan_times))
        .bind(("jamat", prayer_times.jamat_times))
        .await
    {
        Ok(response) => {
            if let Err(e) = response.check() {
                error!(?e, "Failed to update adhan and jamat times");
                return Ok(responder.internal_server_error(
                    "Failed to update adhan and jamat times due to database error".to_string(),
                ));
            }
        }
        Err(e) => {
            error!(?e, "Failed to update adhan and jamat times");
            return Ok(responder.internal_server_error(
                "Failed to update adhan and jamat times due to database error".to_string(),
            ));
        }
    }

    Ok(responder.ok("Successfully updated jamat and adhan times".to_string()))
}

#[server(input = Json, output = Json, prefix = "/mosques", endpoint = "add-admin")]
pub async fn add_admin(
    requested_user: String,
    mosque_id: String,
) -> Result<ApiResponse<String>, ServerFnError> {
    let (response_options, db, mosque_supervisor) =
        match get_authenticated_user_and_context::<String>().await {
            Ok(ctx) => ctx,
            Err(e) => return Ok(e),
        };
    let responder = ServerResponse::new(response_options);

    let requested_user: RecordId = match parse_record_id(&requested_user, "requested_user") {
        Ok(id) => id,
        Err(e) => return Ok(e),
    };

    let mosque_id: RecordId = match parse_record_id(&mosque_id, "mosque_id") {
        Ok(id) => id,
        Err(e) => return Ok(e),
    };

    if !mosque_supervisor.is_mosque_supervisor() && !mosque_supervisor.is_app_admin() {
        error!(
            "The user {} trying to elevate other user's permission to mosque_admin is not a mosque_supervisor or app_admin",
            mosque_supervisor.id.to_sql()
        );
        return Ok(responder.unauthorized("The user trying to elevate other user's permission to mosque_admin is not a mosque_supervisor or app_admin".to_string()));
    }

    let relation_query = r#"
        RELATE $requested_user -> handles -> $mosque
            SET granted_by = $mosque_supervisor 
    "#;
    let elevation_result = db
        .query(relation_query)
        .bind(("requested_user", requested_user))
        .bind(("mosque", mosque_id))
        .bind(("mosque_supervisor", mosque_supervisor.id))
        .await;

    match elevation_result {
        Ok(_) => (),
        Err(error) => {
            error!(
                ?error,
                "Failed to elevate the user to a mosque admin due to db error"
            );
            return Ok(responder.internal_server_error(
                "Failed to elevate the user to a mosque admin due to db error".to_string(),
            ));
        }
    }

    Ok(responder.ok("Elevated the user to a requested_user".to_string()))
}

#[server(input = Json, output = Json, prefix = "/mosques", endpoint = "elevate-user-to-mosque-supervisor")]
pub async fn elevate_user_to_mosque_supervisor(
    user_id: String,
) -> Result<ApiResponse<String>, ServerFnError> {
    let (response_options, db, app_admin) =
        match get_authenticated_user_and_context::<String>().await {
            Ok(ctx) => ctx,
            Err(e) => return Ok(e),
        };
    let responder = ServerResponse::new(response_options);

    let user_id: RecordId = match parse_record_id(&user_id, "user_id") {
        Ok(id) => id,
        Err(e) => return Ok(e),
    };

    let result = elevate_user(app_admin.id, user_id, "mosque_supervisor".to_string(), &db).await;

    match result {
        Ok(success_msg) => return Ok(responder.ok(success_msg)),
        Err(elevation_error) => match elevation_error {
            UserElevationError::Unauthorized => {
                return Ok(responder
                    .unauthorized("You are not authorized to perform this action".to_string()));
            }
            UserElevationError::AdminNotFound => {
                return Ok(responder.unauthorized("Admin user not found".to_string()));
            }
            UserElevationError::TargetUserNotFound => {
                return Ok(responder.not_found("User to elevate not found".to_string()));
            }
            UserElevationError::AlreadyElevated(role) => {
                return Ok(responder.conflict(format!("User is already a {}", role)));
            }
            UserElevationError::SelfElevationNotAllowed => {
                return Ok(responder.bad_request("You cannot elevate yourself".to_string()));
            }
            UserElevationError::DatabaseError(db_err) => {
                error!(?db_err, "Database error during user elevation");
                return Ok(responder.internal_server_error(
                    "Internal server error during elevation".to_string(),
                ));
            }
        },
    }
}

#[server(input = GetUrl, output = Json, prefix = "/mosques", endpoint = "favorite")]
pub async fn get_favorite_mosque(
    lat: Option<f64>,
    lon: Option<f64>,
) -> Result<ApiResponse<MixedMosqueResponse>, ServerFnError> {
    let (response_options, db, user) =
        match get_authenticated_user_and_context::<MixedMosqueResponse>().await {
            Ok(ctx) => ctx,
            Err(e) => return Ok(e),
        };

    let responder = ServerResponse::new(response_options);
    let user_id = user.id;

    if lat.is_some() && lon.is_some() {
        let closest_favorited_mosque_query = r#"
            SELECT *, geo::distance(location, $point) AS distance
            FROM $user_id -> favorited -> mosques
            ORDER BY distance ASC
            LIMIT 1
            FETCH imam, muazzin;
        "#;

        let point = Geometry::Point((lon.unwrap(), lat.unwrap()).into());

        let query_result = db
            .query(closest_favorited_mosque_query)
            .bind(("user_id", user_id))
            .bind(("point", point))
            .await;

        let closest_favorited_mosque_result = match query_result {
            Ok(mut res) => res.take::<Option<MosqueSearchResult>>(0),
            Err(e) => {
                error!(
                    ?e,
                    "Some db error occured while quering for the user's closest favorite mosque"
                );
                return Ok(responder.internal_server_error::<MixedMosqueResponse>(
                    "DB error occured while getting the closest favorite mosque of the user"
                        .to_string(),
                ));
            }
        };

        let closest_favorited_mosque: MosqueSearchResult = match closest_favorited_mosque_result {
            Ok(Some(mosque)) => mosque,
            Ok(None) => {
                return Ok(responder.not_found::<MixedMosqueResponse>(
                    "The user doesn't have any favorite mosques".to_string(),
                ));
            }
            Err(e) => {
                error!(?e, "No favorite mosques for the user have been found");
                return Ok(responder.not_found::<MixedMosqueResponse>(
                    "The user doesn't have any favorite mosques".to_string(),
                ));
            }
        };

        let closest_favorited_mosque_response_result =
            enrich_mosques_with_contacts(vec![closest_favorited_mosque], &db).await;

        let closest_favorited_mosque_response: MosqueResponse =
            match closest_favorited_mosque_response_result {
                Ok(mut mosque) => mosque.swap_remove(0),
                Err(e) => {
                    error!(
                        ?e,
                        "Unable to enrich the closest favorite mosque with contacts"
                    );
                    return Ok(responder.internal_server_error::<MixedMosqueResponse>(
                        "Unable to create enriched mosque data with contacts".to_string(),
                    ));
                }
            };

        return Ok(
            responder.ok::<MixedMosqueResponse>(MixedMosqueResponse::SingleMosque(
                closest_favorited_mosque_response,
            )),
        );
    }

    if lat.is_some() {
        return Ok(responder.bad_request::<MixedMosqueResponse>(
            "Both latitude and longitude must be provided to find the closest favorite mosque"
                .to_string(),
        ));
    }

    if lon.is_some() {
        return Ok(responder.bad_request::<MixedMosqueResponse>(
            "Both latitude and longitude must be provided to find the closest favorite mosque"
                .to_string(),
        ));
    }

    let favorite_mosques_query = r#"
       SELECT *
       FROM $user_id -> favorited -> mosques
       FETCH imam, muazzin; 
    "#;

    let result = db
        .query(favorite_mosques_query)
        .bind(("user_id", user_id))
        .await;

    let favorite_mosques_result = match result {
        Ok(mut res) => res.take(0),
        Err(e) => {
            error!(
                ?e,
                "Some db error occured while quering for the user's favorite mosques"
            );
            return Ok(responder.internal_server_error::<MixedMosqueResponse>(
                "DB error occured while getting the favorite mosques of the user".to_string(),
            ));
        }
    };

    let favorite_mosques: Vec<MosqueSearchResult> = match favorite_mosques_result {
        Ok(mosques) => mosques,
        Err(e) => {
            error!(?e, "No favorite mosques for the user have been found");
            return Ok(responder.not_found::<MixedMosqueResponse>(
                "The user doesn't have any favorite mosques".to_string(),
            ));
        }
    };

    let favorite_mosques_response_result =
        enrich_mosques_with_contacts(favorite_mosques, &db).await;

    let favorite_mosques_response: Vec<MosqueResponse> = match favorite_mosques_response_result {
        Ok(mosques) => mosques,
        Err(e) => {
            error!(?e, "Unable to enrichthe mosques with contacts");
            return Ok(responder.internal_server_error::<MixedMosqueResponse>(
                "Unable to create enriched mosque data with contacts".to_string(),
            ));
        }
    };

    return Ok(responder
        .ok::<MixedMosqueResponse>(MixedMosqueResponse::MosquesVec(favorite_mosques_response)));
}

#[server(input = Json, output = Json, prefix = "/mosques", endpoint = "add-favorite")]
pub async fn add_favorite(mosque_id: String) -> Result<ApiResponse<String>, ServerFnError> {
    let (response_options, db, user) = match get_authenticated_user_and_context::<String>().await {
        Ok(ctx) => ctx,
        Err(e) => return Ok(e),
    };
    let responder = ServerResponse::new(response_options);

    let mosque_id = match parse_record_id(&mosque_id, "mosque_id") {
        Ok(id) => id,
        Err(e) => return Ok(e),
    };

    // Favouriting twice must not create a second edge.
    let existing_favorite_query =
        "SELECT VALUE id FROM favorited WHERE in = $user_id AND out = $mosque_id LIMIT 1";
    let existing_favorite_result = db
        .query(existing_favorite_query)
        .bind(("user_id", user.id.clone()))
        .bind(("mosque_id", mosque_id.clone()))
        .await;
    match existing_favorite_result {
        Ok(mut res) => match res.take::<Option<RecordId>>(0) {
            Ok(Some(_)) => {
                return Ok(responder.ok(
                    "The mosque is already in the user's favorite list".to_string(),
                ));
            }
            Ok(None) => {}
            Err(e) => {
                error!(?e, "Failed to check the favorite list");
                return Ok(responder.internal_server_error(
                    "Failed to favorite a mosque".to_string(),
                ));
            }
        },
        Err(e) => {
            error!(?e, "Failed to check the favorite list");
            return Ok(responder.internal_server_error(
                "Failed to favorite a mosque".to_string(),
            ));
        }
    }

    let favorite_query = r#"
        RELATE $user_id -> favorited -> $mosque_id;
        "#;

    let result = db
        .query(favorite_query)
        .bind(("user_id", user.id))
        .bind(("mosque_id", mosque_id))
        .await;

    match result {
        Ok(_) => (),
        Err(e) => {
            error!(?e, "Database error");
            return Ok(responder.internal_server_error("Failed to favorite a mosque".to_string()));
        }
    }

    Ok(responder.ok("Successfully added the mosque to user's favorite list".to_string()))
}

#[server(input = DeleteUrl, output = Json, prefix = "/mosques", endpoint = "/remove-favorite")]
pub async fn remove_favorite(mosque_id: String) -> Result<ApiResponse<String>, ServerFnError> {
    let (response_options, db, user) = match get_authenticated_user_and_context::<String>().await {
        Ok(ctx) => ctx,
        Err(e) => return Ok(e),
    };
    let responder = ServerResponse::new(response_options);

    let mosque_id = match parse_record_id(&mosque_id, "mosque_id") {
        Ok(id) => id,
        Err(e) => return Ok(e),
    };

    let remove_favorite_query = "DELETE favorited WHERE in = $user_id AND out = $mosque_id";

    let result = db
        .query(remove_favorite_query)
        .bind(("user_id", user.id))
        .bind(("mosque_id", mosque_id))
        .await;

    match result {
        Ok(_) => (),
        Err(e) => {
            error!(?e, "Failed to remove favorited mosque for the user");
            return Ok(responder.internal_server_error(
                "Failed to remove favorited mosque for the user".to_string(),
            ));
        }
    }

    Ok(responder.ok("Successfully removed the mosque from favorite list of the user".to_string()))
}

#[server(input = PatchJson, output = Json, prefix = "/mosques", endpoint = "update-personnel")]
pub async fn update_mosque_personnel(
    person_type: String,
    person_id: String,
    mosque_id: String,
) -> Result<ApiResponse, ServerFnError> {
    let (response_options, db, auth_user) =
        match get_authenticated_user_and_context::<String>().await {
            Ok(ctx) => ctx,
            Err(e) => return Ok(e),
        };
    let responder = ServerResponse::new(response_options);

    if person_type != "imam" && person_type != "muazzin" {
        return Ok(
            responder.bad_request("person_type must be either 'imam' or 'muazzin'".to_string())
        );
    }

    let person_id: RecordId = match parse_record_id(&person_id, "person_id") {
        Ok(id) => id,
        Err(e) => return Ok(e),
    };

    let mosque_id: RecordId = match parse_record_id(&mosque_id, "mosque_id") {
        Ok(id) => id,
        Err(e) => return Ok(e),
    };

    if !auth_user.is_app_admin()
        && let Err(e) = is_mosque_admin(&auth_user.id, &mosque_id, &db).await
    {
        let response = match e {
            UserElevationError::Unauthorized => {
                let msg = "The user trying to update mosque info is not an admin of that mosque"
                    .to_string();
                error!("{}", msg);
                responder.unauthorized(msg)
            }
            _ => {
                let msg = "Failed to verify admin permissions".to_string();
                error!("{}", msg);
                responder.internal_server_error(msg)
            }
        };
        return Ok(response);
    }

    let update_query = format!(
        "UPDATE mosques SET {} = $person_id WHERE id = $mosque_id",
        person_type
    );
    let result = db
        .query(update_query)
        .bind(("person_id", person_id))
        .bind(("mosque_id", mosque_id))
        .await;

    match result {
        Ok(_) => Ok(responder.ok(format!(
            "Successfully updated mosque {} information",
            person_type
        ))),
        Err(e) => {
            error!(?e, "Failed to update mosque personnel");
            Ok(responder.internal_server_error(
                "Failed to update mosque personnel due to database error".to_string(),
            ))
        }
    }
}
