SELECT "id", "name", "user_id"
FROM "tags"
WHERE "id" = $1::uuid
  AND "user_id" = $2::uuid