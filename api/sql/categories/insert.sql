INSERT INTO "categories" ("name", "slug", "user_id")
VALUES ($1::varchar, $2::varchar, $3::uuid)
ON CONFLICT ("slug", "user_id") DO NOTHING
RETURNING "id", "name", "slug", "user_id"