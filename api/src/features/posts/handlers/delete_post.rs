use axum::extract;
use axum::http;

use crate::errors;
use crate::features::auth;
use crate::features::posts::models;
use crate::features::posts::repository;
use crate::shared;

#[utoipa::path(
    delete,
    path = "/{slug}",
    params(
        ("slug" = models::PostSlug, Path, description = "Post slug")
    ),
    description = "Delete Post by it's slug",
    tag = "Posts",
    responses(
        (status = 204, description = "No Content"),
        (status = 404, description = "the Post not found", body = shared::responses::ProblemDetails),
        (status = 500, description = "Internal server error", body = shared::responses::ProblemDetails),
    )
)]
pub async fn delete_post(
    axum::Extension(current_user): axum::Extension<auth::models::CurrentUser>,
    extract::Path(slug): extract::Path<models::PostSlug>,
    extract::State(db): extract::State<sea_orm::DatabaseConnection>,
) -> Result<http::StatusCode, errors::ApiError> {
    let deleted = {
        let slug = slug.clone();
        db.transaction_async(async move |tx| {
            repository::posts(tx, current_user.id).delete_by_slug(&slug).await
        })
        .await
        .map_err(errors::ServerError::from)?
    };

    match deleted {
        Some(_) => Ok(http::StatusCode::NO_CONTENT),
        None => {
            let error = errors::ClientError::not_found(format!("Post not found slug={}", slug.as_ref()));
            Err(error.into())
        }
    }
}
