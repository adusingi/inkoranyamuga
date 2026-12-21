import {
  integer,
  pgTable,
  serial,
  text,
  timestamp,
} from "drizzle-orm/pg-core";

export const domains = pgTable("domains", {
  id: serial("id").primaryKey(),
  name: text("name").notNull().unique(),
});

export const entries = pgTable("entries", {
  id: serial("id").primaryKey(),
  entryId: text("entry_id").notNull().unique(),
  headwordKin: text("headword_kin").notNull(),
  pronunciation: text("pronunciation"),
  synonymKin: text("synonym_kin"),
  englishTerms: text("english_terms").array().notNull().default([]),
  frenchTerms: text("french_terms").array().notNull().default([]),
  englishText: text("english_text").notNull().default(""),
  frenchText: text("french_text").notNull().default(""),
  domainId: integer("domain_id").references(() => domains.id),
  definitionKin: text("definition_kin").notNull(),
  sourcePage: integer("source_page"),
  sourceYear: integer("source_year"),
});

export const apiKeys = pgTable("api_keys", {
  id: serial("id").primaryKey(),
  keyHash: text("key_hash").notNull().unique(),
  keyPrefix: text("key_prefix").notNull(),
  name: text("name").notNull(),
  email: text("email").notNull(),
  createdAt: timestamp("created_at").notNull().defaultNow(),
  lastUsedAt: timestamp("last_used_at"),
  revokedAt: timestamp("revoked_at"),
  requestCount: integer("request_count").notNull().default(0),
});

export type Domain = typeof domains.$inferSelect;
export type Entry = typeof entries.$inferSelect;
export type EntryWithDomain = Entry & { domainName: string | null };
export type ApiKey = typeof apiKeys.$inferSelect;
