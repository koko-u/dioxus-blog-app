SELECT "id", "name", "user_id"
FROM "tags"
WHERE "name" = $1::varchar
  AND "user_id" = $2::uuid