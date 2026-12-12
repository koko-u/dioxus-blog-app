SELECT "id", "name", "slug", "user_id"
FROM "categories"
WHERE "user_id" = $1::uuid
ORDER BY "name", "id";