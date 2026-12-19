use axum::extract;

use crate::errors;
use crate::features::auth;
use crate::features::posts::requests;
use crate::features::posts::responses;
use crate::shared;

#[utoipa::path(
    post,
    path = "",
    request_body = requests::CreatePostRequest,
    description = "Create new Post",
    tag = "Posts",
    responses(
        (status = 201, description = "Created new Tag", body = responses::PostResponse),
        (status = 400, description = "Validation Error", body = shared::responses::ProblemDetails),
        (status = 500, description = "Internal Server Error", body = shared::responses::ProblemDetails)
    )
)]
pub async fn create_post(
    axum::Extension(current_user): axum::Extension<auth::models::CurrentUser>,
    extract::State(db): extract::State<sea_orm::DatabaseConnection>,
    extract::State(slug_creator): extract::State<shared::services::SlugCreator>,
    extract::Json(request): extract::Json<requests::CreatePostRequest>,
) -> Result<shared::responses::Created<responses::PostResponse>, errors::ApiError> {
    Err(errors::ServerError::not_yet_implemented().into())
}
