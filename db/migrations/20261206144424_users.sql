-- migrate:up
CREATE TABLE "users"
(
    "id"           uuid          NOT NULL DEFAULT uuidv7(),
    "auth_issuer"  varchar(1024) NOT NULL,
    "auth_subject" varchar(1024) NOT NULL,
    "display_name" varchar(1024) NULL,
    "is_active"    bool          NOT NULL DEFAULT true,
    "created_at"   timestamptz   NOT NULL DEFAULT now(),
    "updated_at"   timestamptz   NOT NULL DEFAULT now(),
    CONSTRAINT "users_pkey" PRIMARY KEY ("id"),
    CONSTRAINT "auth_key" UNIQUE ("auth_issuer", "auth_subject")
);

CREATE INDEX "user_is_active_idx" ON "users" ("is_active");

CREATE TRIGGER "user_update_at_tgr"
    BEFORE UPDATE
    ON "users"
    FOR EACH ROW
EXECUTE PROCEDURE moddatetime("updated_at");

-- migrate:down
DROP TABLE "users";
