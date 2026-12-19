use entity::categories;
use entity::prelude::*;
use sea_orm::ActiveModelTrait as _;
use sea_orm::ColumnTrait as _;
use sea_orm::EntityTrait as _;
use sea_orm::QueryFilter as _;

use crate::errors;
use crate::features::auth;
use crate::features::categories::models;

pub async fn select_by_user_id(
    db: &impl sea_orm::ConnectionTrait,
    user_id: auth::models::UserId,
) -> Result<Vec<categories::Model>, errors::ServerError> {
    let categories = Categories::find()
        .filter(categories::Column::UserId.eq(user_id.into_inner()))
        .all(db)
        .await?;

    Ok(categories)
}

pub async fn select_by_slug(
    db: &impl sea_orm::ConnectionTrait,
    user_id: auth::models::UserId,
    slug: &models::CategorySlug,
) -> Result<Option<categories::Model>, errors::ServerError> {
    let category = Categories::find()
        .filter(
            sea_orm::Condition::all()
                .add(categories::Column::Slug.eq(slug.as_ref()))
                .add(categories::Column::UserId.eq(user_id.into_inner())),
        )
        .one(db)
        .await?;

    Ok(category)
}

pub async fn select_by_name(
    db: &impl sea_orm::ConnectionTrait,
    user_id: auth::models::UserId,
    name: impl Into<String>,
) -> Result<Vec<categories::Model>, errors::ServerError> {
    let categories = Categories::find()
        .filter(
            sea_orm::Condition::all()
                .add(categories::Column::UserId.eq(user_id.into_inner()))
                .add(categories::Column::Slug.eq(name.into())),
        )
        .all(db)
        .await?;

    Ok(categories)
}

pub async fn insert(
    db: &impl sea_orm::ConnectionTrait,
    name: impl Into<String>,
    user_id: auth::models::UserId,
    slug: &models::CategorySlug,
) -> Result<categories::Model, errors::ServerError> {
    let data = categories::ActiveModel {
        name: sea_orm::Set(name.into()),
        slug: sea_orm::Set(slug.to_string()),
        user_id: sea_orm::Set(user_id.into_inner()),
        ..Default::default()
    };
    let category = data.insert(db).await?;

    Ok(category)
}

pub async fn update(
    db: &impl sea_orm::ConnectionTrait,
    set_name: impl Into<String>,
    set_slug: &models::CategorySlug,
    cond_user_id: auth::models::UserId,
    cond_slug: &models::CategorySlug,
) -> Result<Option<categories::Model>, errors::ServerError> {
    let Some(category) = select_by_slug(db, cond_user_id, cond_slug).await? else {
        return Ok(None);
    };
    let mut data: categories::ActiveModel = category.into();
    data.name = sea_orm::Set(set_name.into());
    data.slug = sea_orm::Set(set_slug.to_string());

    let category = data.update(db).await?;
    Ok(Some(category))
}

pub async fn delete(
    db: &impl sea_orm::ConnectionTrait,
    user_id: auth::models::UserId,
    slug: impl Into<String>,
) -> Result<Option<categories::Model>, errors::ServerError> {
    use common::iter_ext::IterExt as _;
    let categories = categories::Entity::delete_many()
        .filter(
            sea_orm::Condition::all()
                .add(categories::Column::Slug.eq(slug.into()))
                .add(categories::Column::UserId.eq(user_id.into_inner())),
        )
        .exec_with_returning(db)
        .await?;

    Ok(categories.into_iter().single_or_none()?)
}
