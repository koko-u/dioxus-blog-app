SELECT "id",
       "auth_issuer",
       "auth_subject",
       "display_name",
       "is_active"
FROM "users"
WHERE "auth_issuer" = $1::varchar
  AND "auth_subject" = $2::varchar
