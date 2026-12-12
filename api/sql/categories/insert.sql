INSERT INTO "categories" ("name", "user_id", "slug")
VALUES ($1::varchar, $2::uuid, $3::varchar)
RETURNING "id", "name", "slug", "user_id"