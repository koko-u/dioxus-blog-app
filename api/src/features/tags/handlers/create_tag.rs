use axum::extract;

use crate::errors;
use crate::features::auth;
use crate::features::tags::models;
use crate::features::tags::requests;
use crate::features::tags::responses;
use crate::repository;
use crate::shared;

#[utoipa::path(
    post,
    path = "",
    request_body = requests::CreateTagRequest,
    description = "Create new Tag",
    tag = "Tags",
    responses(
        (status = 201, description = "Created new Tag", body = responses::TagResponse),
        (status = 400, description = "Validation Error", body = shared::responses::ProblemDetails),
        (status = 500, description = "Internal Server Error", body = shared::responses::ProblemDetails)
    )
)]
pub async fn create_tag(
    axum::Extension(current_user): axum::Extension<auth::models::CurrentUser>,
    extract::State(pool): extract::State<sqlx::PgPool>,
    extract::State(repository): extract::State<repository::AppRepository>,
    extract::Json(request): extract::Json<requests::CreateTagRequest>,
) -> Result<shared::responses::Created<responses::TagResponse>, errors::ApiError> {
    use pipe_trait::Pipe as _;

    let command = request.validate_into(current_user.id, &repository.tags).await?;

    let created = shared::transaction(&pool, |tx| {
        use futures_util::FutureExt as _;
        let tags = repository.tags.clone();

        async move { tags.insert(tx, command.name, command.user_id).await }.boxed()
    })
    .await?;

    let body = created
        .pipe(models::TagModel::from)
        .pipe(responses::TagResponse::from);

    let location = format!("/api/tags/{id}", id = body.id);
    let response = shared::responses::created(location, body);

    Ok(response)
}
