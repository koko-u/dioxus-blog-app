use axum::extract;

use crate::errors;
use crate::features::auth;
use crate::features::tags::models;
use crate::features::tags::repository;
use crate::features::tags::requests;
use crate::features::tags::responses;
use crate::shared;

#[utoipa::path(
    put,
    path = "/{id}",
    params(
        ("id" = models::TagId, Path, description = "Tag Id")
    ),
    description = "Update Tag by it's Id",
    request_body = requests::UpdateTagRequest,
    tag = "Tags",
    responses(
        (status = 200, description = "the Updated Tag", body = responses::TagResponse),
        (status = 400, description = "Validation Error", body = shared::responses::ProblemDetails),
        (status = 500, description = "Internal Server Error", body = shared::responses::ProblemDetails)
    )
)]
pub async fn update_tag(
    axum::Extension(current_user): axum::Extension<auth::models::CurrentUser>,
    extract::Path(id): extract::Path<models::TagId>,
    extract::State(db): extract::State<sea_orm::DatabaseConnection>,
    extract::Json(request): extract::Json<requests::UpdateTagRequest>,
) -> Result<axum::Json<responses::TagResponse>, errors::ApiError> {
    let command = request.validate_into(id, current_user.id, &db).await?;

    let updated = db
        .transaction_async(async move |tx| {
            let tags = repository::tags(tx, current_user.id);
            tags.update(id, command.name).await
        })
        .await
        .map_err(errors::ServerError::from)?;

    match updated {
        Some(tag) => {
            use pipe_trait::Pipe as _;
            tag.pipe(models::TagModel::from)
                .pipe(responses::TagResponse::from)
                .pipe(axum::Json)
                .pipe(Ok)
        }
        None => {
            let error = errors::ClientError::not_found(format!("Tag not found id={id}"));
            Err(error.into())
        }
    }
}
