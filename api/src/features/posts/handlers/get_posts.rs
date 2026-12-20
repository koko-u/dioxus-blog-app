use axum::extract;

use crate::errors;
use crate::features::auth;
use crate::features::posts::models;
use crate::features::posts::repository;
use crate::features::posts::responses;
use crate::shared;

#[utoipa::path(
    get,
    path = "",
    description = "Get All Posts",
    tag = "Posts",
    responses(
        (status = 200, description = "List of Posts", body = Vec<responses::PostResponse>),
        (status = 500, description = "Internal server error", body = shared::responses::ProblemDetails),
    )
)]
pub async fn get_posts(
    axum::Extension(current_user): axum::Extension<auth::models::CurrentUser>,
    extract::State(db): extract::State<sea_orm::DatabaseConnection>,
) -> Result<axum::Json<Vec<responses::PostResponse>>, errors::ApiError> {
    let rows = repository::posts(&db, current_user.id).select_all().await?;

    let response = rows
        .into_iter()
        .map(models::PostModel::from)
        .map(responses::PostResponse::from)
        .collect();

    Ok(axum::Json(response))
}
