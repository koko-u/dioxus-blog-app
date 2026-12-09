WITH "params"("iss") AS (VALUES ('http://localhost:8085/realms/blog-app')),
     "names"("sub", "display_name") AS (VALUES ('b75a9a06-8aed-4a5a-b22a-a5f8f9a7129a', '青木 太郎'),
                                               ('a41777fb-e5a3-4af8-bc3c-9d391e2c2d66', '馬場 次郎'),
                                               ('19c0b3c7-0d67-493a-9f37-d1005dc22c08', '千浦 晶子'))
INSERT
INTO "users" ("auth_issuer", "auth_subject", "display_name")
SELECT "P"."iss", "N"."sub", "N"."display_name"
FROM "params" AS "P"
         CROSS JOIN
     "names" AS "N"