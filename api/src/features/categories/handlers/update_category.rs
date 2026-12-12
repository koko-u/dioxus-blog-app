use axum::extract;

use crate::errors;
use crate::features::auth;
use crate::features::categories::models;
use crate::features::categories::requests;
use crate::features::categories::responses;
use crate::repository;
use crate::shared;

#[utoipa::path(
    put,
    path = "/{slug}",
    params(
        ("slug" = models::CategorySlug, Path, description = "Category slug")
    ),
    description = "Update Category by it's slug",
    request_body = requests::UpdateCategoryRequest,
    tag = "Categories",
    responses(
        (status = 200, description = "the Updated Category", body = responses::CategoryResponse),
        (status = 400, description = "Validation Error", body = shared::responses::ProblemDetails),
        (status = 500, description = "Internal Server Error", body = shared::responses::ProblemDetails)
    )
)]
pub async fn update_category(
    axum::Extension(current_user): axum::Extension<auth::models::CurrentUser>,
    extract::Path(cond_slug): extract::Path<models::CategorySlug>,
    extract::State(pool): extract::State<sqlx::PgPool>,
    extract::State(repository): extract::State<repository::AppRepository>,
    extract::State(slug_creator): extract::State<shared::services::SlugCreator>,
    extract::Json(request): extract::Json<requests::UpdateCategoryRequest>,
) -> Result<axum::Json<responses::CategoryResponse>, errors::ApiError> {
    use futures_util::FutureExt as _;

    let command = request
        .validate_into(current_user.id, cond_slug.clone(), repository.categories.clone())
        .await?;

    let category = shared::transaction(&pool, |tx| {
        async move {
            slug_creator
                .create(&command, tx, |tx, set_slug| {
                    let categories = repository.categories.clone();
                    let set_name = command.set_name.clone();
                    let cond_slug = command.cond_slug.clone();
                    async move {
                        let row = categories
                            .update(tx, set_name, set_slug, current_user.id, cond_slug)
                            .await;
                        row.map(|row| row.map(models::CategoryModel::from))
                    }
                    .boxed()
                })
                .await
        }
        .boxed()
    })
    .await?;

    match category {
        Some(category) => Ok(axum::Json(responses::CategoryResponse::from(category))),
        None => {
            let error = errors::ClientError::not_found(format!("Category not found slug={cond_slug}"));
            Err(error.into())
        }
    }
}
