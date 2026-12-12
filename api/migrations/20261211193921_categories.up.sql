-- migrate:up
CREATE TABLE "categories"
(
    "id"         uuid         NOT NULL DEFAULT uuidv7(),
    "name"       varchar(255) NOT NULL,
    "slug"       varchar(255) NOT NULL,
    "user_id"    uuid         NOT NULL,
    "created_at" timestamptz  NOT NULL DEFAULT now(),
    "updated_at" timestamptz  NOT NULL DEFAULT now(),
    CONSTRAINT "categories_pkey" PRIMARY KEY ("id"),
    CONSTRAINT "category_slug_unique" UNIQUE ("slug", "user_id"),
    CONSTRAINT "category_user_unique" UNIQUE ("id", "user_id"),
    CONSTRAINT "category_user_id_fkey" FOREIGN KEY ("user_id") REFERENCES "users" ("id") ON DELETE CASCADE
);

CREATE INDEX "category_name_like_idx" ON "categories" USING gin ("name" gin_trgm_ops);
CREATE INDEX "category_user_id_idx" ON "categories" ("user_id");

CREATE TRIGGER "category_update_at_tgr"
    BEFORE UPDATE
    ON "categories"
    FOR EACH ROW
EXECUTE PROCEDURE moddatetime("updated_at");

