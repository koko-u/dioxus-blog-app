use axum::extract;
use entity::prelude::*;
use sea_orm::EntityTrait as _;

use crate::errors;
use crate::features::auth;

#[utoipa::path(get, path = "/health-check")]
pub async fn ok(
    axum::Extension(current_user): axum::Extension<auth::models::CurrentUser>,
    extract::State(db): extract::State<sea_orm::DatabaseConnection>,
) -> Result<String, errors::ApiError> {
    let auth::models::CurrentUser { id, .. } = current_user;
    let user = Users::find_by_id(id.into_inner())
        .one(&db)
        .await
        .map_err(|err| errors::ServerError::from(err))?;

    Ok(format!("OK: {:#?}", user))
}
