#!/usr/bin/env bash

set -euo pipefail

cd "$(dirname "$0")"

REALM=blog-app
KCADM=/opt/keycloak/bin/kcadm.sh

if [[ -z "${KC_BOOTSTRAP_ADMIN_PASSWORD:-}" ]]; then
    echo "KC_BOOTSTRAP_ADMIN_PASSWORD: required" >&2
    exit 1
fi

# 一時的な認証情報の保存先
umask 077
CONFIG_DIR=$(mktemp -d)
trap 'rm -rf "$CONFIG_DIR"' EXIT

kc() {
    "$KCADM" "$@" --config "$CONFIG_DIR/kcadm.config"
}

# 管理者認証
KC_CLI_PASSWORD="$KC_BOOTSTRAP_ADMIN_PASSWORD" \
    kc config credentials \
        --server http://localhost:8080 \
        --realm master \
        --user admin

# create blog-app realm
echo "Creating realm..."
kc create realms \
    --set realm="$REALM" \
    --set enabled=true

# create blog-api client and get the client id
echo "Creating clients..."
BLOG_API_ID=$(kc create clients \
    --target-realm "$REALM" \
    --file clients/blog-api.json \
    --id
)

# create blog-web client and get the client id
BLOG_WEB_ID=$(kc create clients \
    --target-realm "$REALM" \
    --file clients/blog-web.json \
    --id
)

# create audience mapper on the blog-api client
echo "Creating audience mapper..."
kc create \
    "clients/${BLOG_WEB_ID}/protocol-mappers/models" \
    --target-realm "$REALM" \
    --file mappers/blog-api-audience.json

# create user and admin role on blog-api client
echo "Creating client roles..."
kc create \
    "clients/${BLOG_API_ID}/roles" \
    --target-realm "$REALM" \
    --set name=user
kc create \
    "clients/${BLOG_API_ID}/roles" \
    --target-realm "$REALM" \
    --set name=admin

# create users
echo "Creating users..."
kc create users \
    --target-realm "$REALM" \
    --file users/aoki.json
kc create users \
    --target-realm "$REALM" \
    --file users/baba.json
kc create users \
    --target-realm "$REALM" \
    --file users/chiura.json

# assign roles
echo "Assign user roles..."
kc add-roles \
    --target-realm "$REALM" \
    --uusername aoki \
    --cclientid blog-api \
    --rolename user
kc add-roles \
    --target-realm "$REALM" \
    --uusername baba \
    --cclientid blog-api \
    --rolename user \
    --rolename admin
kc add-roles \
    --target-realm "$REALM" \
    --uusername chiura \
    --cclientid blog-api \
    --rolename user

