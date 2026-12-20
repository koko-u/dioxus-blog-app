use crate::features::auth;

mod post_repo;

pub fn posts<C>(db: &C, user_id: auth::models::UserId) -> post_repo::PostRepo<'_, C>
where
    C: sea_orm::ConnectionTrait,
{
    post_repo::PostRepo { db, user_id }
}
