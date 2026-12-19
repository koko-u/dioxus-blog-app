use entity::prelude::*;
use entity::users;
use sea_orm::ColumnTrait as _;
use sea_orm::EntityTrait as _;
use sea_orm::QueryFilter as _;

use crate::errors;

pub async fn select_user_by_subject(
    db: &impl sea_orm::ConnectionTrait,
    iss: impl AsRef<str>,
    sub: impl AsRef<str>,
) -> Result<Option<users::Model>, errors::ServerError> {
    let user = Users::find()
        .filter(
            sea_orm::Condition::all()
                .add(users::Column::AuthIssuer.eq(iss.as_ref()))
                .add(users::Column::AuthSubject.eq(sub.as_ref())),
        )
        .one(db)
        .await?;

    Ok(user)
}
