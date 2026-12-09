fn main() {
    let profile = std::env::var("PROFILE").unwrap();

    let base_url = match profile.as_str() {
        "release" => "https://example.com/api",
        _ => "http://localhost:3000/api",
    };

    println!("cargo::rustc-env=API_BASE_URL={base_url}");
}
