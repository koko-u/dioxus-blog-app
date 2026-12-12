use axum::extract;

use crate::errors;
use crate::features::auth;
use crate::features::categories::models;
use crate::features::categories::responses;
use crate::repository;
use crate::shared;

#[utoipa::path(
    get,
    path = "",
    description = "Get All Categories",
    tag = "Categories",
    responses(
        (status = 200, description = "List of Categories", body = Vec<responses::CategoryResponse>),
        (status = 500, description = "Internal server error", body = shared::responses::ProblemDetails),
    )
)]
pub async fn get_categories(
    axum::Extension(current_user): axum::Extension<auth::models::CurrentUser>,
    extract::State(repository): extract::State<repository::AppRepository>,
) -> Result<axum::Json<Vec<responses::CategoryResponse>>, errors::ApiError> {
    let categories = repository.categories.select_by_user_id(current_user.id).await?;

    let response = categories
        .into_iter()
        .map(models::CategoryModel::from)
        .map(responses::CategoryResponse::from)
        .collect();

    Ok(axum::Json(response))
}
