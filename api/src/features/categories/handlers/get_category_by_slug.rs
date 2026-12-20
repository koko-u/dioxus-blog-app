use axum::extract;

use crate::errors;
use crate::features::auth;
use crate::features::categories::models;
use crate::features::categories::repository;
use crate::features::categories::responses;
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
        (status = 404, description = "the Category is not found", body = shared::responses::ProblemDetails),
        (status = 500, description = "Internal server error", body = shared::responses::ProblemDetails),
    )
)]
pub async fn get_category_by_slug(
    axum::Extension(current_user): axum::Extension<auth::models::CurrentUser>,
    extract::Path(slug): extract::Path<models::CategorySlug>,
    extract::State(db): extract::State<sea_orm::DatabaseConnection>,
) -> Result<axum::Json<responses::CategoryResponse>, errors::ApiError> {
    use pipe_trait::Pipe as _;

    let categories = repository::categories(&db, current_user.id);
    let category = categories.select_by_slug(&slug).await?;

    match category {
        Some(category) => {
            let response = category
                .pipe(models::CategoryModel::from)
                .pipe(responses::CategoryResponse::from);
            Ok(axum::Json(response))
        }
        None => {
            let error = errors::ClientError::not_found(format!("Category not found slug={slug}"));
            Err(error.into())
        }
    }
}
