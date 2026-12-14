UPDATE "tags"
SET "name" = $2::varchar
WHERE "id" = $1::uuid
  AND "user_id" = $3::uuid
RETURNING "id", "name", "user_id"