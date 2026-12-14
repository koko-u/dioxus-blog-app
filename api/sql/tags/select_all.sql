SELECT "id", "name", "user_id"
FROM "tags"
WHERE "user_id" = $1::uuid