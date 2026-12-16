use leptos::{prelude::ServerFnError, server_fn::codec::Json, *};
#[cfg(feature = "ssr")]
use serde::Deserialize;
#[cfg(feature = "ssr")]
use surrealdb::types::{Datetime, ToSql, SurrealValue};
#[cfg(feature = "ssr")]
use tracing::error;

#[cfg(feature = "ssr")]
use crate::database::read::education_read;
use crate::models::api_responses::ApiResponse;
#[cfg(feature = "ssr")]
use crate::models::gamification::{Achievement, Certificate};
use crate::models::gamification::{
    AchievementOnClient, CertificateOnClient, LeaderboardEntry, UserStreakOnClient,
};
#[cfg(feature = "ssr")]
use crate::models::user::User;
#[cfg(feature = "ssr")]
use crate::utils::datetime::datetime_to_fixed;
#[cfg(feature = "ssr")]
use crate::utils::ssr::{ServerResponse, get_authenticated_user_and_context};

#[cfg(feature = "ssr")]
#[derive(Debug, Deserialize, SurrealValue)]
struct EarnedWithAchievement {
    pub out: Achievement,
    pub earned_at: Datetime,
}

#[cfg(feature = "ssr")]
#[derive(Debug, Deserialize, SurrealValue)]
struct UserStreakWithUser {
    pub user: User,
    pub current_streak: i32,
    pub longest_streak: i32,
}

// The lesson sidebar only renders three badge names. Resolve the session once
// and fetch both parts together, without downloading full achievement records.
#[server(input = Json, output = Json, prefix = "/education", endpoint = "lesson-sidebar")]
pub async fn fetch_lesson_sidebar() -> Result<ApiResponse<(UserStreakOnClient, Vec<String>)>, ServerFnError> {
    let (options, db, user) = match get_authenticated_user_and_context().await {
        Ok(ctx) => ctx,
        Err(e) => return Ok(e),
    };
    let responder = ServerResponse::new(options);
    let result = education_read(&db, async |db| {
        db
            .query(
                "SELECT current_streak, longest_streak, last_activity_date FROM user_streaks
                 WHERE user = $user_id LIMIT 1;
                 SELECT VALUE out.name FROM earned WHERE in = $user_id LIMIT 3;",
            )
            .bind(("user_id", user.id.clone()))
            .await
            .and_then(|response| response.check())
            .and_then(|mut response| {
                let streak: Option<UserStreakOnClient> = response.take(0)?;
                let badges: Vec<String> = response.take(1)?;
                Ok((streak.unwrap_or_default(), badges))
            })
    })
    .await;
    match result {
        Ok(data) => Ok(responder.ok(data)),
        Err(e) => {
            error!(?e, "Failed to fetch lesson sidebar");
            Ok(responder.internal_server_error("Failed to fetch lesson sidebar".to_string()))
        }
    }
}

#[server(input = Json, output = Json, prefix = "/education", endpoint = "streak")]
pub async fn fetch_streak() -> Result<ApiResponse<UserStreakOnClient>, ServerFnError> {
    let (response_options, db, user) =
        match get_authenticated_user_and_context::<UserStreakOnClient>().await {
            Ok(ctx) => ctx,
            Err(e) => return Ok(e),
        };
    let responder = ServerResponse::new(response_options);

    let mut db_response = match db
        .query("SELECT current_streak, longest_streak, last_activity_date FROM user_streaks WHERE user = $user_id LIMIT 1")
        .bind(("user_id", user.id))
        .await
    {
        Ok(res) => res,
        Err(e) => {
            error!(?e, "Failed to fetch streak");
            return Ok(responder.internal_server_error("Failed to fetch streak".to_string()));
        }
    };
    let streak: Option<UserStreakOnClient> = match db_response.take(0) {
        Ok(v) => v,
        Err(e) => {
            error!(?e, "Failed to parse streak");
            return Ok(responder.internal_server_error("Failed to parse streak".to_string()));
        }
    };

    let payload = streak.unwrap_or(UserStreakOnClient {
        current_streak: 0,
        longest_streak: 0,
        last_activity_date: None,
    });

    Ok(responder.ok(payload))
}

#[server(input = Json, output = Json, prefix = "/education", endpoint = "achievements")]
pub async fn fetch_achievements() -> Result<ApiResponse<Vec<AchievementOnClient>>, ServerFnError> {
    let (response_options, db, user) =
        match get_authenticated_user_and_context::<Vec<AchievementOnClient>>().await {
            Ok(ctx) => ctx,
            Err(e) => return Ok(e),
        };
    let responder = ServerResponse::new(response_options);

    let mut db_response = match db
        .query("SELECT out, earned_at FROM earned WHERE in = $user_id FETCH out")
        .bind(("user_id", user.id))
        .await
    {
        Ok(res) => res,
        Err(e) => {
            error!(?e, "Failed to fetch achievements");
            return Ok(responder.internal_server_error("Failed to fetch achievements".to_string()));
        }
    };
    let rows: Vec<EarnedWithAchievement> = match db_response.take(0) {
        Ok(v) => v,
        Err(e) => {
            error!(?e, "Failed to parse achievements");
            return Ok(responder.internal_server_error("Failed to parse achievements".to_string()));
        }
    };

    let payload = rows
        .into_iter()
        .map(|row| AchievementOnClient {
            id: row.out.id.to_sql(),
            name: row.out.name,
            slug: row.out.slug,
            description: row.out.description,
            icon: row.out.icon,
            category: row.out.category,
            points: row.out.points,
            earned_at: Some(datetime_to_fixed(row.earned_at)),
        })
        .collect::<Vec<_>>();

    Ok(responder.ok(payload))
}

#[server(input = Json, output = Json, prefix = "/education", endpoint = "certificates")]
pub async fn fetch_certificates() -> Result<ApiResponse<Vec<CertificateOnClient>>, ServerFnError> {
    let (response_options, db, user) =
        match get_authenticated_user_and_context::<Vec<CertificateOnClient>>().await {
            Ok(ctx) => ctx,
            Err(e) => return Ok(e),
        };
    let responder = ServerResponse::new(response_options);

    let mut db_response = match db
        .query("SELECT * FROM certificates WHERE user = $user_id")
        .bind(("user_id", user.id))
        .await
    {
        Ok(res) => res,
        Err(e) => {
            error!(?e, "Failed to fetch certificates");
            return Ok(responder.internal_server_error("Failed to fetch certificates".to_string()));
        }
    };
    let certificates: Vec<Certificate> = match db_response.take(0) {
        Ok(v) => v,
        Err(e) => {
            error!(?e, "Failed to parse certificates");
            return Ok(responder.internal_server_error("Failed to parse certificates".to_string()));
        }
    };

    let payload = certificates
        .into_iter()
        .map(|cert| CertificateOnClient {
            id: cert.id.to_sql(),
            course_id: cert.course.to_sql(),
            certificate_number: cert.certificate_number,
            issued_at: datetime_to_fixed(cert.issued_at),
            pdf_url: cert.pdf_url,
        })
        .collect::<Vec<_>>();

    Ok(responder.ok(payload))
}

#[server(input = Json, output = Json, prefix = "/education", endpoint = "leaderboard")]
pub async fn fetch_leaderboard() -> Result<ApiResponse<Vec<LeaderboardEntry>>, ServerFnError> {
    let (response_options, db, _user) =
        match get_authenticated_user_and_context::<Vec<LeaderboardEntry>>().await {
            Ok(ctx) => ctx,
            Err(e) => return Ok(e),
        };
    let responder = ServerResponse::new(response_options);

    let mut db_response = match db
        .query("SELECT user, current_streak, longest_streak FROM user_streaks FETCH user ORDER BY current_streak DESC LIMIT 20")
        .await
    {
        Ok(res) => res,
        Err(e) => {
            error!(?e, "Failed to fetch leaderboard");
            return Ok(responder.internal_server_error("Failed to fetch leaderboard".to_string()));
        }
    };
    let rows: Vec<UserStreakWithUser> = match db_response.take(0) {
        Ok(v) => v,
        Err(e) => {
            error!(?e, "Failed to parse leaderboard");
            return Ok(responder.internal_server_error("Failed to parse leaderboard".to_string()));
        }
    };

    let payload = rows
        .into_iter()
        .map(|row| LeaderboardEntry {
            user_id: row.user.id.to_sql(),
            display_name: row.user.display_name,
            current_streak: row.current_streak,
            longest_streak: row.longest_streak,
        })
        .collect::<Vec<_>>();

    Ok(responder.ok(payload))
}
