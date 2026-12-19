workspace_root := justfile_directory()

_default:
    @just --list

build_web:
    @dx build --platform web --package web
build_api:
    @cargo build --package api --all-features

# build project
[parallel]
build: build_web build_api

run_web:
    @dx serve --platform web --package web --port 4200
run_api:
    @cargo watch --clear --quiet --exec "run --package api --bin server --features api-doc"

# run project
[parallel]
run: run_web run_api

# format
fmt:
    @cargo +nightly fmt
    env RUSTUP_TOOLCHAIN=nightly  dx fmt --package web

# docker up
dup:
    @docker compose -f {{ workspace_root }}/docker/compose.yml up -d

# docker down
dwn:
    @docker compose -f {{ workspace_root }}/docker/compose.yml down

# get keycloak test jwt token
[env("RUST_LOG", "info")]
get-token username password:
    @xh --check-status --form --body \
        POST 'http://localhost:8085/realms/blog-app/protocol/openid-connect/token' \
        client_id=blog-web \
        grant_type=password \
        scope=openid \
        username={{ username }} \
        password={{ password }} \
        | jq -r '.access_token'

# generate entities
[env("RUSTUP_TOOLCHAIN", "nightly")]
sea-orm:
    @sea-orm-cli generate entity \
        --output-dir {{ workspace_root }}/entity/src \
        --lib \
        --entity-format dense \
        --date-time-crate time \
        --ignore-tables _sqlx_migrations \
        --er-diagram
    @cargo +nightly fmt --package entity -- \
        --config format_generated_files=true
