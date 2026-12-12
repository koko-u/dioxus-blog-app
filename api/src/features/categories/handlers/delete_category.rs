use axum::extract;
use axum::http;

use crate::errors;
use crate::features::auth;
use crate::features::categories::models;
use crate::repository;
use crate::shared;

#[utoipa::path(
    delete,
    path = "/{slug}",
    params(
        ("slug" = models::CategorySlug, Path, description = "Category slug")
    ),
    description = "Delete Category by it's slug",
    tag = "Categories",
    responses(
        (status = 204, description = "No Content"),
        (status = 404, description = "the Product not found", body = shared::responses::ProblemDetails),
        (status = 500, description = "Internal server error", body = shared::responses::ProblemDetails),
    )
)]
pub async fn delete_category(
    axum::Extension(current_user): axum::Extension<auth::models::CurrentUser>,
    extract::Path(slug): extract::Path<models::CategorySlug>,
    extract::State(pool): extract::State<sqlx::PgPool>,
    extract::State(repository): extract::State<repository::AppRepository>,
) -> Result<http::StatusCode, errors::ApiError> {
    use futures_util::FutureExt as _;

    let deleted_row = shared::transaction(&pool, |tx| {
        let categories = repository.categories.clone();
        let slug = slug.clone();
        async move { categories.delete(tx, current_user.id, &slug).await }.boxed()
    })
    .await?;

    match deleted_row {
        Some(_) => Ok(http::StatusCode::NO_CONTENT),
        None => {
            let error = errors::ClientError::not_found("Category not found slug={slug}");
            Err(error.into())
        }
    }
}
