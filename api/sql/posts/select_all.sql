WITH "target_posts" AS (SELECT "id", "title", "slug", "content", "category_id", "user_id"
                        FROM "posts"
                        WHERE "user_id" = $1::uuid)
SELECT "P"."id",
       "P"."title",
       "P"."slug",
       "P"."content",
       "P".user_id,
       "U"."display_name",
       "P"."category_id",
       "C"."name" AS "category_name",
       "C"."slug" AS "category_slug",
       "T"."id"   AS "tag_id",
       "T"."name" AS "tag_name"
FROM "target_posts" AS "P"
         INNER JOIN
     "users" AS "U"
     ON
         "P"."user_id" = "U"."id"
         INNER JOIN
     "categories" AS "C"
     ON
         "P"."category_id" = "C"."id"
             AND
         "P"."user_id" = "C"."user_id"
         LEFT OUTER JOIN
     "post_tags" AS "PT"
     ON
         "P"."id" = "PT"."post_id"
             AND
         "P"."user_id" = "PT"."user_id"
         LEFT OUTER JOIN
     "tags" AS "T"
     ON
         "PT"."tag_id" = "T"."id"
             AND
         "PT"."user_id" = "T"."user_id"