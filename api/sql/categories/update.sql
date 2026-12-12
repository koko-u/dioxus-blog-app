UPDATE "categories"
SET "name" = $1::varchar,
    "slug" = $2::varchar
WHERE "user_id" = $3::uuid
  AND "slug" = $4::varchar
RETURNING "id", "name", "slug", "user_id"