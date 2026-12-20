use axum::extract;

use crate::errors;
use crate::features::auth;
use crate::features::categories::commands;
use crate::features::categories::models;
use crate::features::categories::repository;
use crate::features::categories::requests;
use crate::features::categories::responses;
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
        (status = 404, description = "the Category not Found", body = shared::responses::ProblemDetails),
        (status = 500, description = "Internal Server Error", body = shared::responses::ProblemDetails)
    )
)]
pub async fn update_category(
    axum::Extension(current_user): axum::Extension<auth::models::CurrentUser>,
    extract::Path(cond_slug): extract::Path<models::CategorySlug>,
    extract::State(db): extract::State<sea_orm::DatabaseConnection>,
    extract::State(slug_creator): extract::State<shared::services::SlugCreator>,
    extract::Json(request): extract::Json<requests::UpdateCategoryRequest>,
) -> Result<axum::Json<responses::CategoryResponse>, errors::ApiError> {
    use futures_util::FutureExt as _;

    let command = request
        .validate_into(current_user.id, cond_slug.clone(), &db)
        .await?;

    let updated = db
        .transaction_async(async move |tx| {
            let slug_source = command.clone();
            let inner_command = command.clone();
            slug_creator
                .create(&slug_source, tx, move |tx, set_slug| {
                    let categories = repository::categories(tx, current_user.id);
                    let commands::UpdateCategoryCommand {
                        set_name, cond_slug, ..
                    } = inner_command.clone();
                    let set_slug = models::CategorySlug::new(set_slug);
                    async move { categories.update(set_name, &set_slug, &cond_slug).await }.boxed()
                })
                .await
        })
        .await
        .map_err(errors::ServerError::from)?;

    match updated {
        Some(updated) => {
            use pipe_trait::Pipe as _;
            updated
                .pipe(models::CategoryModel::from)
                .pipe(responses::CategoryResponse::from)
                .pipe(axum::Json)
                .pipe(Ok)
        }
        None => {
            let error = errors::ClientError::not_found(format!("Category not found slug={cond_slug}"));
            Err(error.into())
        }
    }
}
