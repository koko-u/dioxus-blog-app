use entity::prelude::*;
use entity::tags;
use sea_orm::ActiveModelTrait as _;
use sea_orm::ColumnTrait as _;
use sea_orm::EntityTrait as _;
use sea_orm::QueryFilter as _;

use crate::errors;
use crate::features::auth;
use crate::features::tags::models;

#[derive(Debug, Clone)]
pub struct TagRepo<'c, C> {
    pub db: &'c C,
    pub user_id: auth::models::UserId,
}

impl<'c, C> TagRepo<'c, C>
where
    C: sea_orm::ConnectionTrait,
{
    pub async fn select_all(self) -> Result<Vec<tags::Model>, errors::ServerError> {
        let tags = Tags::find()
            .filter(tags::Column::UserId.eq(self.user_id.into_inner()))
            .all(self.db)
            .await?;
        Ok(tags)
    }

    pub async fn select_by_id(self, id: models::TagId) -> Result<Option<tags::Model>, errors::ServerError> {
        let tag = Tags::find()
            .filter(
                sea_orm::Condition::all()
                    .add(tags::Column::Id.eq(id.into_inner()))
                    .add(tags::Column::UserId.eq(self.user_id.into_inner())),
            )
            .one(self.db)
            .await?;
        Ok(tag)
    }

    pub async fn select_by_name(
        self,
        name: impl Into<String>,
    ) -> Result<Vec<tags::Model>, errors::ServerError> {
        let tags = Tags::find()
            .filter(
                sea_orm::Condition::all()
                    .add(tags::Column::Id.eq(name.into()))
                    .add(tags::Column::UserId.eq(self.user_id.into_inner())),
            )
            .all(self.db)
            .await?;
        Ok(tags)
    }

    pub async fn insert(self, name: impl Into<String>) -> Result<tags::Model, errors::ServerError> {
        let data = tags::ActiveModel {
            name: sea_orm::Set(name.into()),
            user_id: sea_orm::Set(self.user_id.into_inner()),
            ..Default::default()
        };
        let tag = data.insert(self.db).await?;
        Ok(tag)
    }

    pub async fn update(
        self,
        id: models::TagId,
        name: impl Into<String>,
    ) -> Result<Option<tags::Model>, errors::ServerError> {
        let db = self.db;
        let Some(tag) = self.select_by_id(id).await? else {
            return Ok(None);
        };
        let mut data: tags::ActiveModel = tag.into();
        data.name = sea_orm::Set(name.into());

        let tag = data.update(db).await?;
        Ok(Some(tag))
    }

    pub async fn delete(self, id: models::TagId) -> Result<Option<tags::Model>, errors::ServerError> {
        use common::iter_ext::IterExt as _;
        let tags = tags::Entity::delete_many()
            .filter(
                sea_orm::Condition::all()
                    .add(tags::Column::Id.eq(id.into_inner()))
                    .add(tags::Column::UserId.eq(self.user_id.into_inner())),
            )
            .exec_with_returning(self.db)
            .await?;

        Ok(tags.into_iter().single_or_none()?)
    }
}
