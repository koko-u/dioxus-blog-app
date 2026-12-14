INSERT INTO "tags" ("name", "user_id")
VALUES ($1::varchar, $2::uuid)
RETURNING "id", "name", "user_id";