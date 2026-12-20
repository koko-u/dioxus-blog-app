-- migrate:up
CREATE TABLE "tags"
(
    "id"         uuid         NOT NULL DEFAULT uuidv7(),
    "name"       varchar(255) NOT NULL,
    "user_id"    uuid         NOT NULL,
    "created_at" timestamptz  NOT NULL DEFAULT now(),
    "updated_at" timestamptz  NOT NULL DEFAULT now(),
    CONSTRAINT "tags_pkey" PRIMARY KEY ("id"),
    CONSTRAINT "tag_name_user_id_unique" UNIQUE ("name", "user_id"),
    CONSTRAINT "tag_id_user_id_unique" UNIQUE ("id", "user_id"),
    CONSTRAINT "tag_user_id_fkey" FOREIGN KEY ("user_id") REFERENCES "users" ("id") ON DELETE CASCADE
);

CREATE INDEX "tag_name_like_idx" ON "tags" USING gin ("name" gin_trgm_ops);
CREATE INDEX "tag_user_id_idx" ON "tags" ("user_id");

CREATE TRIGGER "tag_update_at_tgr"
    BEFORE UPDATE
    ON "tags"
    FOR EACH ROW
EXECUTE PROCEDURE moddatetime("updated_at");
