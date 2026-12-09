use crate::errors;
use crate::features::auth::rows;

pub async fn select_user_by_subject(
    pool: &sqlx::PgPool,
    iss: impl AsRef<str>,
    sub: impl AsRef<str>,
) -> Result<Option<rows::UserRow>, errors::ServerError> {
    let mut conn = pool.acquire().await?;
    let row = sqlx::query_file_as!(
        rows::UserRow,
        "sql/users/select_by_subject.sql",
        iss.as_ref(),
        sub.as_ref()
    )
    .fetch_optional(conn.as_mut())
    .await?;
    Ok(row)
}
