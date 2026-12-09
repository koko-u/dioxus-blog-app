use axum::extract;

use crate::errors;
use crate::features::auth;
use crate::state;

#[utoipa::path(get, path = "/health-check")]
pub async fn ok(
    axum::Extension(current_user): axum::Extension<auth::models::CurrentUser>,
    extract::State(state): extract::State<state::AppState>,
) -> Result<String, errors::ApiError> {
    let auth::models::CurrentUser { id, .. } = current_user;
    let mut conn = state.pool.acquire().await.map_err(errors::ServerError::from)?;
    let user = sqlx::query_as!(
        auth::rows::UserRow,
        r#"SELECT id, auth_issuer, auth_subject, display_name, is_active
                      FROM users WHERE id = $1::uuid"#,
        id.into_inner()
    )
    .fetch_optional(conn.as_mut())
    .await
    .map_err(errors::ServerError::from)?;

    Ok(format!("OK: {:#?}", user))
}
