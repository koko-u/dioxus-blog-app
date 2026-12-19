use entity::posts;
use entity::prelude::*;
use sea_orm::ColumnTrait as _;
use sea_orm::QueryFilter as _;

use crate::errors;
use crate::features::auth;

pub async fn select_all(
    db: &impl sea_orm::ConnectionTrait,
    user_id: auth::models::UserId,
) -> Result<Vec<posts::ModelEx>, errors::ServerError> {
    let posts = Posts::load()
        .with(Users)
        .with(Categories)
        .with(Tags)
        .filter(posts::Column::UserId.eq(user_id.into_inner()))
        .all(db)
        .await?;

    Ok(posts)
}
