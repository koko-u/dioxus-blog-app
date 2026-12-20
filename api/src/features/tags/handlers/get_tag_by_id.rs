use axum::extract;

use crate::errors;
use crate::features::auth;
use crate::features::tags::models;
use crate::features::tags::repository;
use crate::features::tags::responses;
use crate::shared;

#[utoipa::path(
    get,
    path = "/{id}",
    params(
        ("id" = models::TagId, Path, description = "Tag Id")
    ),
    description = "Get Tag by Id",
    tag = "Tags",
    responses(
        (status = 200, description = "Tag Data", body = responses::TagResponse),
        (status = 404, description = "the Product is not found", body = shared::responses::ProblemDetails),
        (status = 500, description = "Internal server error", body = shared::responses::ProblemDetails),
    )
)]
pub async fn get_tag_by_id(
    axum::Extension(current_user): axum::Extension<auth::models::CurrentUser>,
    extract::Path(id): extract::Path<models::TagId>,
    extract::State(db): extract::State<sea_orm::DatabaseConnection>,
) -> Result<axum::Json<responses::TagResponse>, errors::ApiError> {
    let tag = repository::tags(&db, current_user.id).select_by_id(id).await?;

    match tag {
        Some(tag) => {
            use pipe_trait::Pipe as _;

            tag.pipe(models::TagModel::from)
                .pipe(responses::TagResponse::from)
                .pipe(axum::Json)
                .pipe(Ok)
        }
        None => {
            let error = errors::ClientError::not_found(format!("Tag not found id={id}"));
            Err(error.into())
        }
    }
}
