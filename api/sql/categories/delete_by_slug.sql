DELETE
FROM "categories"
WHERE "user_id" = $1::uuid
  AND "slug" = $2::varchar
RETURNING "id", "name", "slug", "user_id";