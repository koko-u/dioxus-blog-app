pub fn parse_host(s: &str) -> Result<url::Host, url::ParseError> {
    url::Host::parse(s)
}
