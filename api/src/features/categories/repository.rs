use crate::features::auth;

mod category_repo;

pub fn categories<C>(db: &C, user_id: auth::models::UserId) -> category_repo::CategoryRepo<'_, C>
where
    C: sea_orm::ConnectionTrait,
{
    category_repo::CategoryRepo { db, user_id }
}
