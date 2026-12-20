use entity::categories;
use entity::prelude::*;
use sea_orm::ActiveModelTrait as _;
use sea_orm::ColumnTrait as _;
use sea_orm::EntityTrait as _;
use sea_orm::QueryFilter as _;

use crate::errors;
use crate::features::auth;
use crate::features::categories::models;

#[derive(Debug, Clone)]
pub struct CategoryRepo<'c, C> {
    pub db: &'c C,
    pub user_id: auth::models::UserId,
}

impl<'c, C> CategoryRepo<'c, C>
where
    C: sea_orm::ConnectionTrait,
{
    pub async fn select_by_id(
        self,
        id: models::CategoryId,
    ) -> Result<Option<categories::Model>, errors::ServerError> {
        let category = Categories::find()
            .filter(
                sea_orm::Condition::all()
                    .add(categories::Column::Id.eq(id.into_inner()))
                    .add(categories::Column::UserId.eq(self.user_id.into_inner())),
            )
            .one(self.db)
            .await?;

        Ok(category)
    }

    pub async fn select_all(self) -> Result<Vec<categories::Model>, errors::ServerError> {
        let categories = Categories::find()
            .filter(categories::Column::UserId.eq(self.user_id.into_inner()))
            .all(self.db)
            .await?;

        Ok(categories)
    }

    pub async fn select_by_slug(
        self,
        slug: &models::CategorySlug,
    ) -> Result<Option<categories::Model>, errors::ServerError> {
        let category = Categories::find()
            .filter(
                sea_orm::Condition::all()
                    .add(categories::Column::Slug.eq(slug.as_ref()))
                    .add(categories::Column::UserId.eq(self.user_id.into_inner())),
            )
            .one(self.db)
            .await?;

        Ok(category)
    }

    pub async fn select_by_name(
        self,
        name: impl Into<String>,
    ) -> Result<Vec<categories::Model>, errors::ServerError> {
        let categories = Categories::find()
            .filter(
                sea_orm::Condition::all()
                    .add(categories::Column::UserId.eq(self.user_id.into_inner()))
                    .add(categories::Column::Slug.eq(name.into())),
            )
            .all(self.db)
            .await?;

        Ok(categories)
    }

    pub async fn insert(
        self,
        name: impl Into<String>,
        slug: &models::CategorySlug,
    ) -> Result<categories::Model, errors::ServerError> {
        let data = categories::ActiveModel {
            name: sea_orm::Set(name.into()),
            slug: sea_orm::Set(slug.to_string()),
            user_id: sea_orm::Set(self.user_id.into_inner()),
            ..Default::default()
        };
        let category = data.insert(self.db).await?;

        Ok(category)
    }

    pub async fn update(
        self,
        set_name: impl Into<String>,
        set_slug: &models::CategorySlug,
        cond_slug: &models::CategorySlug,
    ) -> Result<Option<categories::Model>, errors::ServerError> {
        let db = self.db;
        let Some(category) = self.select_by_slug(cond_slug).await? else {
            return Ok(None);
        };
        let mut data: categories::ActiveModel = category.into();
        data.name = sea_orm::Set(set_name.into());
        data.slug = sea_orm::Set(set_slug.to_string());

        let category = data.update(db).await?;
        Ok(Some(category))
    }

    pub async fn delete(
        self,
        slug: impl Into<String>,
    ) -> Result<Option<categories::Model>, errors::ServerError> {
        use common::iter_ext::IterExt as _;
        let categories = categories::Entity::delete_many()
            .filter(
                sea_orm::Condition::all()
                    .add(categories::Column::Slug.eq(slug.into()))
                    .add(categories::Column::UserId.eq(self.user_id.into_inner())),
            )
            .exec_with_returning(self.db)
            .await?;

        Ok(categories.into_iter().single_or_none()?)
    }
}
