use axum_keycloak_auth::instance;
use axum_keycloak_auth::layer;
use axum_keycloak_auth::role;

use crate::config;

pub fn create_auth_layer<R>(config: &config::IdProviderConfig) -> layer::KeycloakAuthLayer<R>
where
    R: role::Role,
{
    let instance = instance::KeycloakAuthInstance::new(
        instance::KeycloakConfig::builder()
            .server(config.url().clone())
            .realm(config.realm().to_string())
            .build(),
    );

    // Passthrough mode = Block により、認証に失敗すると後続のミドルウェアは実行されない
    // persist_raw_claims = false により、JWTの生の Claims は保持しない
    // expected_audiences の設定で、想定した発行元の JWT のみを許可する
    layer::KeycloakAuthLayer::builder()
        .instance(instance)
        .passthrough_mode(axum_keycloak_auth::PassthroughMode::Block)
        .persist_raw_claims(false)
        .expected_audiences(vec![config.audience().to_string()])
        .build()
}
