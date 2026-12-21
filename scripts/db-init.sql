-- Runs automatically on first PostgreSQL container boot (empty volume).
-- Subsequent boots skip this entirely.

CREATE EXTENSION IF NOT EXISTS pg_trgm;

CREATE TABLE IF NOT EXISTS "api_keys" (
  "id" serial PRIMARY KEY NOT NULL,
  "key_hash" text NOT NULL,
  "key_prefix" text NOT NULL,
  "name" text NOT NULL,
  "email" text NOT NULL,
  "created_at" timestamp DEFAULT now() NOT NULL,
  "last_used_at" timestamp,
  "revoked_at" timestamp,
  "request_count" integer DEFAULT 0 NOT NULL,
  CONSTRAINT "api_keys_key_hash_unique" UNIQUE("key_hash")
);

CREATE TABLE IF NOT EXISTS "domains" (
  "id" serial PRIMARY KEY NOT NULL,
  "name" text NOT NULL,
  CONSTRAINT "domains_name_unique" UNIQUE("name")
);

CREATE TABLE IF NOT EXISTS "entries" (
  "id" serial PRIMARY KEY NOT NULL,
  "entry_id" text NOT NULL,
  "headword_kin" text NOT NULL,
  "pronunciation" text,
  "synonym_kin" text,
  "english_terms" text[] DEFAULT '{}' NOT NULL,
  "french_terms" text[] DEFAULT '{}' NOT NULL,
  "english_text" text DEFAULT '' NOT NULL,
  "french_text" text DEFAULT '' NOT NULL,
  "domain_id" integer,
  "definition_kin" text NOT NULL,
  "source_page" integer,
  "source_year" integer,
  CONSTRAINT "entries_entry_id_unique" UNIQUE("entry_id")
);

ALTER TABLE "entries"
  ADD CONSTRAINT "entries_domain_id_domains_id_fk"
  FOREIGN KEY ("domain_id") REFERENCES "domains"("id")
  ON DELETE no action ON UPDATE no action;
