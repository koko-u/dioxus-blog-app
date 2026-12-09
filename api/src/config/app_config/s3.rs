#[derive(Debug, Clone, clap::Args)]
pub struct S3Config {
    #[arg(long, env = "AWS_ACCESS_KEY_ID", default_value = "fsadmin")]
    aws_access_key_id: String,
    #[arg(long, env = "AWS_SECRET_ACCESS_KEY", default_value = "secret")]
    aws_secret_access_key: secrecy::SecretString,
    #[arg(long, env = "AWS_REGION", default_value = "us-east-1")]
    aws_region: String,
    #[arg(long, env = "AWS_S3_ENDPOINT_URL", default_value = "http://localhost:9000")]
    aws_s3_endpoint_url: url::Url,
}

impl S3Config {
    pub async fn config(&self) -> aws_sdk_s3::Config {
        let sdk_config = aws_config::defaults(aws_sdk_s3::config::BehaviorVersion::latest())
            .region(aws_config::Region::new(self.aws_region.to_string()))
            .load()
            .await;

        aws_sdk_s3::config::Builder::from(&sdk_config)
            .endpoint_url(self.aws_s3_endpoint_url.as_str())
            .force_path_style(true)
            .build()
    }

    pub fn base_url(&self) -> url::Url {
        self.aws_s3_endpoint_url.clone()
    }
}
