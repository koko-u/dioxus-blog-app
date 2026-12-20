use axum::extract;
use axum::http;

use crate::errors;
use crate::features::auth;
use crate::features::tags::models;
use crate::features::tags::repository;
use crate::shared;

#[utoipa::path(
    delete,
    path = "/{id}",
    params(
        ("id" = models::TagId, Path, description = "Tag Id")
    ),
    description = "Delete Tag by Id",
    tag = "Tags",
    responses(
        (status = 204, description = "No Content"),
        (status = 404, description = "the Product not found", body = shared::responses::ProblemDetails),
        (status = 500, description = "Internal server error", body = shared::responses::ProblemDetails),
    )
)]
pub async fn delete_tag(
    axum::Extension(current_user): axum::Extension<auth::models::CurrentUser>,
    extract::Path(id): extract::Path<models::TagId>,
    extract::State(db): extract::State<sea_orm::DatabaseConnection>,
) -> Result<http::StatusCode, errors::ApiError> {
    let deleted = db
        .transaction_async(async move |tx| {
            let tags = repository::tags(tx, current_user.id);
            tags.delete(id).await
        })
        .await
        .map_err(|err| errors::ServerError::from(err))?;

    match deleted {
        Some(_) => Ok(http::StatusCode::NO_CONTENT),
        None => {
            let error = errors::ClientError::not_found(format!("Tag not found id={id}"));
            Err(error.into())
        }
    }
}
