pub fn uuid_v7(value: &str, _: &()) -> garde::Result {
    let parsed = match value.parse::<uuid::Uuid>() {
        Ok(uuid) => uuid,
        Err(_) => {
            let error = garde::Error::new("should be a valid UUID");
            return Err(error);
        }
    };

    match (parsed.get_variant(), parsed.get_version()) {
        (uuid::Variant::RFC4122, Some(uuid::Version::SortRand)) => Ok(()),
        _ => {
            let error = garde::Error::new("should be a valid UUID v7");
            Err(error)
        }
    }
}

pub fn uuid_v7_opt(value: &Option<String>, context: &()) -> garde::Result {
    match value {
        Some(value) => uuid_v7(value, context),
        None => Ok(()),
    }
}
