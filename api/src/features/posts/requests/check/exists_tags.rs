use crate::errors;
use crate::features::auth;
use crate::features::tags;

pub async fn exists_tags(
    db: &impl sea_orm::ConnectionTrait,
    user_id: auth::models::UserId,
    tag_ids: &[String],
) -> Result<Result<Vec<tags::models::TagId>, garde::Report>, errors::ServerError> {
    let mut vec = Vec::new();
    let mut report = garde::Report::new();
    let tag_ids_path = garde::Path::new("tag_ids");
    for tag_id in tag_ids.iter().map(|id| id.parse::<tags::models::TagId>()) {
        let tag_id = tag_id?;
        let tag = tags::repository::tags(db, user_id).select_by_id(tag_id).await?;
        if tag.is_none() {
            report.append(
                tag_ids_path.clone(),
                garde::Error::new(format!("There is no tag data, tag_id={tag_id}")),
            );
        }
        vec.push(tag_id);
    }
    if report.is_empty() {
        return Ok(Ok(vec));
    }

    Ok(Err(report))
}
