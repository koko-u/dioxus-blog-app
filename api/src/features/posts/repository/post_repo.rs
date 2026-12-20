use entity::post_tags;
use entity::posts;
use entity::prelude::*;
use sea_orm::ActiveModelTrait as _;
use sea_orm::ColumnTrait as _;
use sea_orm::EntityTrait as _;
use sea_orm::QueryFilter as _;

use crate::errors;
use crate::features::auth;
use crate::features::categories;
use crate::features::posts::models;
use crate::features::tags;

#[derive(Debug, Clone)]
pub struct PostRepo<'c, C> {
    pub db: &'c C,
    pub user_id: auth::models::UserId,
}

impl<'c, C> PostRepo<'c, C>
where
    C: sea_orm::ConnectionTrait,
{
    pub async fn select_all(self) -> Result<Vec<posts::ModelEx>, errors::ServerError> {
        let posts = Posts::load()
            .with(Users)
            .with(Categories)
            .with(Tags)
            .filter(posts::Column::UserId.eq(self.user_id.into_inner()))
            .all(self.db)
            .await?;

        Ok(posts)
    }

    pub async fn select_by_id(
        self,
        id: models::PostId,
    ) -> Result<Option<posts::ModelEx>, errors::ServerError> {
        let post = Posts::load()
            .with(Users)
            .with(Categories)
            .with(Tags)
            .filter(
                sea_orm::Condition::all()
                    .add(posts::Column::Id.eq(id.into_inner()))
                    .add(posts::Column::UserId.eq(self.user_id.into_inner())),
            )
            .one(self.db)
            .await?;

        Ok(post)
    }

    pub async fn insert(
        self,
        title: impl Into<String>,
        slug: &models::PostSlug,
        content: &Option<String>,
        category_id: categories::models::CategoryId,
    ) -> Result<posts::Model, errors::ServerError> {
        let data = posts::ActiveModel {
            title: sea_orm::Set(title.into()),
            slug: sea_orm::Set(slug.to_string()),
            content: sea_orm::Set(content.clone()),
            user_id: sea_orm::Set(self.user_id.into_inner()),
            category_id: sea_orm::Set(category_id.into_inner()),
            ..Default::default()
        };
        let row = data.insert(self.db).await?;
        Ok(row)
    }

    pub async fn associate_tags(
        self,
        post_id: models::PostId,
        tag_ids: &[tags::models::TagId],
    ) -> Result<Vec<post_tags::Model>, errors::ServerError> {
        let data = tag_ids.iter().map(|tag_id| post_tags::ActiveModel {
            post_id: sea_orm::Set(post_id.into_inner()),
            tag_id: sea_orm::Set(tag_id.into_inner()),
            user_id: sea_orm::Set(self.user_id.into_inner()),
        });

        let result = PostTags::insert_many(data).exec_with_returning(self.db).await?;
        Ok(result)
    }
}
