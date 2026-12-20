use crate::errors;
use crate::features::auth;
use crate::features::categories;

pub async fn exists_category(
    db: &impl sea_orm::ConnectionTrait,
    user_id: auth::models::UserId,
    category_id: &Option<String>,
) -> Result<Result<Option<categories::models::CategoryId>, garde::Report>, errors::ServerError> {
    let Some(category_id) = &category_id else {
        // skip validation
        return Ok(Ok(None));
    };

    // String into CategoryId
    let category_id = category_id.parse::<categories::models::CategoryId>()?;
    // find category by id
    let category = categories::repository::categories(db, user_id)
        .select_by_id(category_id)
        .await?;

    let report = match category {
        Some(_) => Ok(Some(category_id)),
        None => {
            let mut report = garde::Report::new();
            report.append(
                garde::Path::new("category_id"),
                garde::Error::new("There is no category data"),
            );
            Err(report)
        }
    };

    Ok(report)
}
