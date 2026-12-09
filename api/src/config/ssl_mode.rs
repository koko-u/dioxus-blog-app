#[derive(Debug, Copy, Clone, Eq, PartialEq, derive_more::Display, derive_more::FromStr)]
pub enum SslMode {
    #[display("disable")]
    Disable,
    #[display("allow")]
    Allow,
    #[display("prefer")]
    Prefer,
    #[display("require")]
    Require,
    #[display("verify-ca")]
    VerifyCa,
    #[display("verify-full")]
    VerifyFull,
}
