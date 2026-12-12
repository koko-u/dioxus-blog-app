use axum::extract;

use crate::errors;
use crate::features::auth;
use crate::features::categories::models;
use crate::features::categories::requests;
use crate::features::categories::responses;
use crate::repository;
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
    extract::State(pool): extract::State<sqlx::PgPool>,
    extract::State(repository): extract::State<repository::AppRepository>,
    extract::State(slug_creator): extract::State<shared::services::SlugCreator>,
    extract::Json(request): extract::Json<requests::CreateCategoryRequest>,
) -> Result<shared::responses::Created<responses::CategoryResponse>, errors::ApiError> {
    use futures_util::FutureExt as _;

    // validate request
    let command = request.validate_into()?;

    // create category
    let category = shared::transaction::<_, _, _>(&pool, |tx| {
        async move {
            slug_creator
                .create(&command, tx, |tx, slug| {
                    let categories = repository.categories.clone();
                    let name = command.name.clone();
                    let user_id = current_user.id;
                    async move {
                        let row = categories.insert(tx, name.as_str(), slug, user_id).await;
                        match row {
                            // success insert row
                            Ok(Some(row)) => Ok(Some(models::CategoryModel::from(row))),
                            // slug value is conflict
                            Ok(None) => Ok(None),
                            // SQL command error
                            Err(err) => Err(err),
                        }
                    }
                    .boxed()
                })
                .await
        }
        .boxed()
    })
    .await?;

    let location = format!("/api/categories/{}", category.id);
    Ok(shared::responses::created(location, category.into()))
}
