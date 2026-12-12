-- migrate:up
CREATE TABLE "comments"
(
    "id"         uuid        NOT NULL DEFAULT uuidv7(),
    "content"    text        NOT NULL,
    "post_id"    uuid        NOT NULL,
    "user_id"    uuid        NOT NULL,
    "created_at" timestamptz NOT NULL DEFAULT now(),
    "updated_at" timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT "comments_pkey" PRIMARY KEY ("id"),
    CONSTRAINT "comment_post_id_fkey" FOREIGN KEY ("post_id") REFERENCES "posts" ("id") ON DELETE CASCADE,
    CONSTRAINT "comment_user_id_fkey" FOREIGN KEY ("user_id") REFERENCES "users" ("id") ON DELETE CASCADE
);

CREATE INDEX "comment_post_id_idx" ON "comments" ("post_id");
CREATE INDEX "comment_user_id_idx" ON "comments" ("user_id");

CREATE TRIGGER "comment_update_at_tgr"
    BEFORE UPDATE
    ON "comments"
    FOR EACH ROW
EXECUTE PROCEDURE moddatetime("updated_at");

