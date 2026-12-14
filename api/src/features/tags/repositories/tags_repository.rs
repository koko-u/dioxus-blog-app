use crate::errors;
use crate::features::auth;
use crate::features::tags::models;
use crate::features::tags::rows;
use crate::shared;

#[derive(Debug, Clone, derive_more::From, derive_more::Deref)]
pub struct TagsRepository(sqlx::PgPool);

impl TagsRepository {
    pub async fn select_all(
        &self,
        user_id: auth::models::UserId,
    ) -> Result<Vec<rows::TagRow>, errors::ServerError> {
        let mut conn = self.acquire().await?;
        let tags = sqlx::query_file_as!(rows::TagRow, "sql/tags/select_all.sql", user_id.into_inner())
            .fetch_all(conn.as_mut())
            .await?;
        Ok(tags)
    }

    pub async fn select_by_id(
        &self,
        id: models::TagId,
        user_id: auth::models::UserId,
    ) -> Result<Option<rows::TagRow>, errors::ServerError> {
        let mut conn = self.acquire().await?;
        let tag = sqlx::query_file_as!(
            rows::TagRow,
            "sql/tags/select_by_id.sql",
            id.into_inner(),
            user_id.into_inner()
        )
        .fetch_optional(conn.as_mut())
        .await?;
        Ok(tag)
    }

    pub async fn select_by_name(
        &self,
        name: impl AsRef<str>,
        user_id: auth::models::UserId,
    ) -> Result<Vec<rows::TagRow>, errors::ServerError> {
        let mut conn = self.acquire().await?;
        let tags = sqlx::query_file_as!(
            rows::TagRow,
            "sql/tags/select_by_name.sql",
            name.as_ref(),
            user_id.into_inner()
        )
        .fetch_all(conn.as_mut())
        .await?;
        Ok(tags)
    }

    pub async fn insert(
        &self,
        tx: &mut shared::Tx<'_>,
        name: impl AsRef<str>,
        user_id: auth::models::UserId,
    ) -> Result<rows::TagRow, errors::ServerError> {
        let tag = sqlx::query_file_as!(
            rows::TagRow,
            "sql/tags/insert.sql",
            name.as_ref(),
            user_id.into_inner()
        )
        .fetch_one(tx.conn())
        .await?;

        Ok(tag)
    }

    pub async fn update(
        &self,
        tx: &mut shared::Tx<'_>,
        id: models::TagId,
        name: impl AsRef<str>,
        user_id: auth::models::UserId,
    ) -> Result<Option<rows::TagRow>, errors::ServerError> {
        let row = sqlx::query_file_as!(
            rows::TagRow,
            "sql/tags/update.sql",
            id.into_inner(),
            name.as_ref(),
            user_id.into_inner()
        )
        .fetch_optional(tx.conn())
        .await?;
        Ok(row)
    }

    pub async fn delete(
        &self,
        tx: &mut shared::Tx<'_>,
        id: models::TagId,
        user_id: auth::models::UserId,
    ) -> Result<Option<rows::TagRow>, errors::ServerError> {
        let row = sqlx::query_file_as!(
            rows::TagRow,
            "sql/tags/delete_by_id.sql",
            id.into_inner(),
            user_id.into_inner()
        )
        .fetch_optional(tx.conn())
        .await?;
        Ok(row)
    }
}
