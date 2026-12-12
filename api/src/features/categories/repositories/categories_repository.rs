use futures_util::future;

use crate::errors;
use crate::features::auth;
use crate::features::categories::models;
use crate::features::categories::rows;
use crate::shared;

#[derive(Debug, Clone, derive_more::From)]
pub struct CategoriesRepository(sqlx::PgPool);

impl<'c> sqlx::Acquire<'c> for CategoriesRepository {
    type Database = sqlx::Postgres;
    type Connection = sqlx::pool::PoolConnection<sqlx::Postgres>;

    fn acquire(self) -> future::BoxFuture<'c, Result<Self::Connection, sqlx::Error>> {
        use futures_util::FutureExt as _;

        self.0.acquire().boxed()
    }

    fn begin(self) -> future::BoxFuture<'c, Result<sqlx::Transaction<'c, Self::Database>, sqlx::Error>> {
        use futures_util::FutureExt as _;

        let pool = self.0.clone();
        async move { pool.begin().await }.boxed()
    }
}

impl CategoriesRepository {
    pub async fn select_by_user_id(
        self,
        user_id: auth::models::UserId,
    ) -> Result<Vec<rows::CategoryRow>, errors::ServerError> {
        use sqlx::Acquire as _;

        let mut conn = self.acquire().await?;
        let rows = sqlx::query_file_as!(
            rows::CategoryRow,
            "sql/categories/select_by_user_id.sql",
            user_id.into_inner()
        )
        .fetch_all(conn.as_mut())
        .await?;

        Ok(rows)
    }

    pub async fn select_by_slug(
        self,
        user_id: auth::models::UserId,
        slug: &models::CategorySlug,
    ) -> Result<Option<rows::CategoryRow>, errors::ServerError> {
        use sqlx::Acquire as _;

        let mut conn = self.acquire().await?;
        let row = sqlx::query_file_as!(
            rows::CategoryRow,
            "sql/categories/select_by_slug.sql",
            user_id.into_inner(),
            slug.as_ref()
        )
        .fetch_optional(conn.as_mut())
        .await?;

        Ok(row)
    }

    pub async fn select_by_name(
        self,
        user_id: auth::models::UserId,
        name: impl AsRef<str>,
    ) -> Result<Vec<rows::CategoryRow>, errors::ServerError> {
        use sqlx::Acquire as _;

        let mut conn = self.acquire().await?;
        let rows = sqlx::query_file_as!(
            rows::CategoryRow,
            "sql/categories/select_by_name.sql",
            user_id.into_inner(),
            name.as_ref()
        )
        .fetch_all(conn.as_mut())
        .await?;

        Ok(rows)
    }

    pub async fn insert(
        self,
        tx: &mut shared::Tx<'_>,
        name: impl AsRef<str>,
        user_id: auth::models::UserId,
        slug: &models::CategorySlug,
    ) -> Result<rows::CategoryRow, errors::ServerError> {
        let row = sqlx::query_file_as!(
            rows::CategoryRow,
            "sql/categories/insert.sql",
            name.as_ref(),
            user_id.into_inner(),
            slug.as_ref(),
        )
        .fetch_one(tx.conn())
        .await?;

        Ok(row)
    }

    pub async fn update(
        self,
        tx: &mut shared::Tx<'_>,
        set_name: impl AsRef<str>,
        set_slug: impl AsRef<str>,
        cond_user_id: auth::models::UserId,
        cond_slug: impl AsRef<str>,
    ) -> Result<Option<rows::CategoryRow>, errors::ServerError> {
        let row = sqlx::query_file_as!(
            rows::CategoryRow,
            "sql/categories/update.sql",
            set_name.as_ref(),
            set_slug.as_ref(),
            cond_user_id.into_inner(),
            cond_slug.as_ref()
        )
        .fetch_optional(tx.conn())
        .await?;

        tracing::debug!(set_name=?set_name.as_ref(), "DEBUG SET name");
        tracing::debug!(set_slug=?set_slug.as_ref(), "DEBUG SET slug");
        tracing::debug!(cond_user_id=?cond_user_id, "DEBUG WHERE user_id");
        tracing::debug!(cond_slug=?cond_slug.as_ref(), "DEBUG WHERE slug");

        tracing::debug!(row=?row, "DEBUG update data");

        Ok(row)
    }

    pub async fn delete(
        self,
        tx: &mut shared::Tx<'_>,
        user_id: auth::models::UserId,
        slug: impl AsRef<str>,
    ) -> Result<Option<rows::CategoryRow>, errors::ServerError> {
        let row = sqlx::query_file_as!(
            rows::CategoryRow,
            "sql/categories/delete_by_slug.sql",
            user_id.into_inner(),
            slug.as_ref()
        )
        .fetch_optional(tx.conn())
        .await?;

        Ok(row)
    }
}
