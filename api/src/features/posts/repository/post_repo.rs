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

    pub async fn select_by_slug(
        self,
        slug: &models::PostSlug,
    ) -> Result<Option<posts::ModelEx>, errors::ServerError> {
        let post = Posts::load()
            .with(Users)
            .with(Categories)
            .with(Tags)
            .filter(
                sea_orm::Condition::all()
                    .add(posts::Column::Slug.eq(slug.to_string()))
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

    pub async fn dissociate(self, post_id: models::PostId) -> Result<(), errors::ServerError> {
        PostTags::delete_many()
            .filter(
                sea_orm::Condition::all()
                    .add(post_tags::Column::UserId.eq(self.user_id.into_inner()))
                    .add(post_tags::Column::PostId.eq(post_id.into_inner())),
            )
            .exec(self.db)
            .await?;

        Ok(())
    }

    pub async fn update(
        self,
        cond_slug: &models::PostSlug,
        title: impl Into<String>,
        slug: &models::PostSlug,
        content: &Option<String>,
        category_id: categories::models::CategoryId,
    ) -> Result<Option<posts::Model>, errors::ServerError> {
        let db = self.db;
        let Some(post) = Posts::find_by_slug(cond_slug.to_string()).one(db).await? else {
            return Ok(None);
        };
        let mut data: posts::ActiveModel = post.into();
        data.title = sea_orm::Set(title.into());
        data.slug = sea_orm::Set(slug.to_string());
        data.content = sea_orm::Set(content.clone());
        data.category_id = sea_orm::Set(category_id.into_inner());

        let post = data.update(db).await?;
        Ok(Some(post))
    }

    pub async fn delete_by_slug(
        self,
        slug: &models::PostSlug,
    ) -> Result<Option<posts::Model>, errors::ServerError> {
        let post = Posts::delete_by_slug(slug.to_string())
            .exec_with_returning(self.db)
            .await?;
        Ok(post)
    }
}
