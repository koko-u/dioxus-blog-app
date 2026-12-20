use axum::extract;

use crate::errors;
use crate::features::auth;
use crate::features::tags::models;
use crate::features::tags::repository;
use crate::features::tags::requests;
use crate::features::tags::responses;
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
    extract::State(db): extract::State<sea_orm::DatabaseConnection>,
    extract::Json(request): extract::Json<requests::CreateTagRequest>,
) -> Result<shared::responses::Created<responses::TagResponse>, errors::ApiError> {
    use pipe_trait::Pipe as _;

    let command = request.validate_into(current_user.id, &db).await?;

    let created = db
        .transaction_async(async move |tx| {
            let tags = repository::tags(tx, current_user.id);
            tags.insert(command.name).await
        })
        .await
        .map_err(|err| errors::ServerError::from(err))?;

    let body = created
        .pipe(models::TagModel::from)
        .pipe(responses::TagResponse::from);

    let location = format!("/api/tags/{id}", id = body.id);
    let response = shared::responses::created(location, body);

    Ok(response)
}
