-- migrate:up
CREATE TABLE "posts"
(
    "id"          uuid         NOT NULL DEFAULT uuidv7(),
    "title"       varchar(255) NOT NULL,
    "slug"        varchar(255) NOT NULL,
    "content"     text         NULL,
    "user_id"     uuid         NOT NULL,
    "category_id" uuid         NOT NULL,
    "created_at"  timestamptz  NOT NULL DEFAULT now(),
    "updated_at"  timestamptz  NOT NULL DEFAULT now(),
    CONSTRAINT "posts_pkey" PRIMARY KEY ("id"),
    CONSTRAINT "post_slug_unique" UNIQUE ("slug"),
    CONSTRAINT "post_id_user_id_unique" UNIQUE ("id", "user_id"),
    CONSTRAINT "post_user_id_fkey" FOREIGN KEY ("user_id") REFERENCES "users" ("id") ON DELETE CASCADE,
    CONSTRAINT "post_category_id_user_id_fkey" FOREIGN KEY ("category_id", "user_id")
        REFERENCES "categories" ("id", "user_id") ON DELETE CASCADE
);

CREATE INDEX "post_title_like_idx" ON "posts" USING gin ("title" gin_trgm_ops);
CREATE INDEX "post_user_id_idx" ON "posts" ("user_id");
CREATE INDEX "post_category_id_user_id_idx" ON "posts" ("category_id", "user_id");

CREATE TRIGGER "post_update_at_tgr"
    BEFORE UPDATE
    ON "posts"
    FOR EACH ROW
EXECUTE PROCEDURE moddatetime("updated_at");

