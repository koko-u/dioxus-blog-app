use futures_util::future;

use crate::errors;
use crate::features::auth;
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
    pub async fn select_all(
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

    pub async fn insert(
        self,
        tx: &mut shared::Tx<'_>,
        name: impl AsRef<str>,
        slug: impl AsRef<str>,
        user_id: auth::models::UserId,
    ) -> Result<Option<rows::CategoryRow>, errors::ServerError> {
        let row = sqlx::query_file_as!(
            rows::CategoryRow,
            "sql/categories/insert.sql",
            name.as_ref(),
            slug.as_ref(),
            user_id.into_inner()
        )
        .fetch_optional(tx.conn())
        .await?;

        Ok(row)
    }
}
