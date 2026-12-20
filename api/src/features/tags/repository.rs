use crate::features::auth;

mod tag_repo;

pub fn tags<C>(db: &C, user_id: auth::models::UserId) -> tag_repo::TagRepo<'_, C>
where
    C: sea_orm::ConnectionTrait,
{
    tag_repo::TagRepo { db, user_id }
}
