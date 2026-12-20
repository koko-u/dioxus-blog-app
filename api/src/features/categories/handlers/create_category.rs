use axum::extract;

use crate::errors;
use crate::features::auth;
use crate::features::categories::models;
use crate::features::categories::repository;
use crate::features::categories::requests;
use crate::features::categories::responses;
use crate::shared;

#[utoipa::path(
    post,
    path = "",
    request_body = requests::CreateCategoryRequest,
    tag = "Categories",
    responses(
        (status = 201, description = "Created new Category", body = responses::CategoryResponse),
        (status = 400, description = "Validation Error", body = shared::responses::ProblemDetails),
        (status = 500, description = "Internal Server Error", body = shared::responses::ProblemDetails)
    )
)]
pub async fn create_category(
    axum::Extension(current_user): axum::Extension<auth::models::CurrentUser>,
    extract::State(db): extract::State<sea_orm::DatabaseConnection>,
    extract::State(slug_creator): extract::State<shared::services::SlugCreator>,
    extract::Json(request): extract::Json<requests::CreateCategoryRequest>,
) -> Result<shared::responses::Created<responses::CategoryResponse>, errors::ApiError> {
    use futures_util::FutureExt as _;
    use pipe_trait::Pipe as _;

    // validate request
    let command = request.validate_into()?;

    // create category
    let created = db
        .transaction_async(async move |tx| {
            let slug_source = command.clone();
            let user_id = current_user.id;
            slug_creator
                .create(&slug_source, tx, move |tx, slug| {
                    let inner_command = command.clone();
                    let slug = models::CategorySlug::new(slug);
                    let categories = repository::categories(tx, user_id);
                    async move {
                        let row = categories.insert(&inner_command.name, &slug).await;
                        match row {
                            Ok(row) => Ok(models::CategoryModel::from(row)),
                            Err(err) => Err(err),
                        }
                    }
                    .boxed()
                })
                .await
        })
        .await
        .map_err(errors::ServerError::from)?;

    let response = created
        .pipe(models::CategoryModel::from)
        .pipe(responses::CategoryResponse::from);
    let location = format!("/api/categories/{}", response.slug);
    Ok(shared::responses::created(location, response))
}

/*
 */
