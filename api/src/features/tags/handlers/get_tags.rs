use axum::extract;

use crate::errors;
use crate::features::auth;
use crate::features::tags::models;
use crate::features::tags::repositories;
use crate::features::tags::responses;
use crate::shared;

#[utoipa::path(
    get,
    path = "",
    description = "Get All Tags",
    tag = "Tags",
    responses(
        (status = 200, description = "List of Tags", body = Vec<responses::TagResponse>),
        (status = 500, description = "Internal server error", body = shared::responses::ProblemDetails),
    )
)]
pub async fn get_tags(
    axum::Extension(current_user): axum::Extension<auth::models::CurrentUser>,
    extract::State(db): extract::State<sea_orm::DatabaseConnection>,
) -> Result<axum::Json<Vec<responses::TagResponse>>, errors::ApiError> {
    let tags = repositories::select_all(&db, current_user.id).await?;

    let tags = tags
        .into_iter()
        .map(models::TagModel::from)
        .map(responses::TagResponse::from)
        .collect();
    Ok(axum::Json(tags))
}
