use axum::extract;
use pipe_trait::Pipe;

use crate::errors;
use crate::features::auth;
use crate::features::categories::models;
use crate::features::categories::responses;
use crate::repository;
use crate::shared;

#[utoipa::path(
    get,
    path = "/{slug}",
    params(
        ("slug" = models::CategorySlug, Path, description = "Category Slug")
    ),
    description = "Get Category by slug",
    tag = "Categories",
    responses(
        (status = 200, description = "Category Data", body = responses::CategoryResponse),
        (status = 404, description = "the Product is not found", body = shared::responses::ProblemDetails),
        (status = 500, description = "Internal server error", body = shared::responses::ProblemDetails),
    )
)]
pub async fn get_category_by_slug(
    axum::Extension(current_user): axum::Extension<auth::models::CurrentUser>,
    extract::Path(slug): extract::Path<models::CategorySlug>,
    extract::State(repository): extract::State<repository::AppRepository>,
) -> Result<axum::Json<responses::CategoryResponse>, errors::ApiError> {
    let row = repository
        .categories
        .select_by_slug(current_user.id, &slug)
        .await?;

    match row {
        Some(row) => {
            let response = row
                .pipe(models::CategoryModel::from)
                .pipe(responses::CategoryResponse::from);
            Ok(axum::Json(response))
        }
        None => {
            let error = errors::ClientError::not_found(format!("Category not found id={slug}"));
            Err(error.into())
        }
    }
}
