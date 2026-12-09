#[derive(Debug, Clone, clap::Args)]
pub struct IdProviderConfig {
    #[arg(long, env = "KEYCLOAK_URL")]
    keycloak_url: url::Url,
    #[arg(long, env = "BLOG_APP_REALM")]
    realm: String,
    #[arg(long, env = "BLOG_API_AUDIENCE")]
    audience: String,
}

impl IdProviderConfig {
    pub fn url(&self) -> &url::Url {
        &self.keycloak_url
    }

    pub fn realm(&self) -> &str {
        &self.realm
    }

    pub fn audience(&self) -> &str {
        &self.audience
    }

    pub fn issuer(&self) -> String {
        let mut url = self.keycloak_url.clone();
        url.path_segments_mut()
            .expect("Keycloak URL is invalid")
            .extend(["realms", self.realm.as_str()]);

        url.to_string()
    }

    pub fn admin_url(&self) -> url::Url {
        let mut url = self.keycloak_url.clone();
        url.path_segments_mut().expect("Keycloak URL is invalid").extend([
            "realms",
            self.realm.as_str(),
            "protocol",
            "openid-connect",
            "token",
        ]);

        url
    }
}
