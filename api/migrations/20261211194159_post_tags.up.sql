-- migrate:up
CREATE TABLE "post_tags"
(
    "post_id" uuid NOT NULL,
    "tag_id"  uuid NOT NULL,
    "user_id" uuid NOT NULL,
    CONSTRAINT "post_tags_pkey" PRIMARY KEY ("post_id", "tag_id"),
    CONSTRAINT "post_tags_post_id_user_id" UNIQUE ("post_id", "user_id"),
    CONSTRAINT "post_tags_tag_id_user_id" UNIQUE ("tag_id", "user_id"),
    CONSTRAINT "post_tags_post_id_fkey" FOREIGN KEY ("post_id") REFERENCES "posts" ("id") ON DELETE CASCADE,
    CONSTRAINT "post_tags_tag_id_fkey" FOREIGN KEY ("tag_id") REFERENCES "tags" ("id") ON DELETE CASCADE
);

CREATE INDEX "post_tags_post_id_idx" ON "post_tags" ("post_id");
CREATE INDEX "post_tags_tag_id_idx" ON "post_tags" ("tag_id");

