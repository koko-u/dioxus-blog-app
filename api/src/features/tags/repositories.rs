use entity::prelude::*;
use entity::tags;
use sea_orm::ActiveModelTrait;
use sea_orm::ColumnTrait as _;
use sea_orm::EntityTrait as _;
use sea_orm::QueryFilter as _;

use crate::errors;
use crate::features::auth;
use crate::features::tags::models;

pub async fn select_all(
    db: &impl sea_orm::ConnectionTrait,
    user_id: auth::models::UserId,
) -> Result<Vec<tags::Model>, errors::ServerError> {
    let tags = Tags::find()
        .filter(tags::Column::UserId.eq(user_id.into_inner()))
        .all(db)
        .await?;
    Ok(tags)
}

pub async fn select_by_id(
    db: &impl sea_orm::ConnectionTrait,
    id: models::TagId,
    user_id: auth::models::UserId,
) -> Result<Option<tags::Model>, errors::ServerError> {
    let tag = Tags::find()
        .filter(
            sea_orm::Condition::all()
                .add(tags::Column::Id.eq(id.into_inner()))
                .add(tags::Column::UserId.eq(user_id.into_inner())),
        )
        .one(db)
        .await?;
    Ok(tag)
}

pub async fn select_by_name(
    db: &impl sea_orm::ConnectionTrait,
    name: impl Into<String>,
    user_id: auth::models::UserId,
) -> Result<Vec<tags::Model>, errors::ServerError> {
    let tags = Tags::find()
        .filter(
            sea_orm::Condition::all()
                .add(tags::Column::Id.eq(name.into()))
                .add(tags::Column::UserId.eq(user_id.into_inner())),
        )
        .all(db)
        .await?;
    Ok(tags)
}

pub async fn insert(
    db: &impl sea_orm::ConnectionTrait,
    name: impl Into<String>,
    user_id: auth::models::UserId,
) -> Result<tags::Model, errors::ServerError> {
    let mut data = tags::ActiveModel {
        name: sea_orm::Set(name.into()),
        user_id: sea_orm::Set(user_id.into_inner()),
        ..Default::default()
    };
    let tag = data.insert(db).await?;
    Ok(tag)
}

pub async fn update(
    db: &impl sea_orm::ConnectionTrait,
    id: models::TagId,
    name: impl Into<String>,
    user_id: auth::models::UserId,
) -> Result<Option<tags::Model>, errors::ServerError> {
    let Some(tag) = select_by_id(db, id, user_id).await? else {
        return Ok(None);
    };
    let mut data: tags::ActiveModel = tag.into();
    data.name = sea_orm::Set(name.into());

    let tag = data.update(db).await?;
    Ok(Some(tag))
}

pub async fn delete(
    db: &impl sea_orm::ConnectionTrait,
    id: models::TagId,
    user_id: auth::models::UserId,
) -> Result<Option<tags::Model>, errors::ServerError> {
    use common::iter_ext::IterExt as _;
    let tags = tags::Entity::delete_many()
        .filter(
            sea_orm::Condition::all()
                .add(tags::Column::Id.eq(id.into_inner()))
                .add(tags::Column::UserId.eq(user_id.into_inner())),
        )
        .exec_with_returning(db)
        .await?;

    Ok(tags.into_iter().single_or_none()?)
}
