import { createHash, randomBytes } from "crypto";
import { db } from "@/lib/db";
import { apiKeys } from "@/lib/db/schema";
import { eq } from "drizzle-orm";

export function generateApiKey(): { key: string; prefix: string; hash: string } {
  const random = randomBytes(24).toString("base64url").slice(0, 32);
  const key = `ink_live_${random}`;
  const prefix = key.slice(0, 16);
  const hash = hashKey(key);
  return { key, prefix, hash };
}

export function hashKey(key: string): string {
  return createHash("sha256").update(key).digest("hex");
}

export async function verifyApiKey(key: string) {
  if (!key.startsWith("ink_live_")) return null;
  const hash = hashKey(key);
  const [record] = await db
    .select()
    .from(apiKeys)
    .where(eq(apiKeys.keyHash, hash))
    .limit(1);

  if (!record || record.revokedAt !== null) return null;

  db.update(apiKeys)
    .set({ lastUsedAt: new Date(), requestCount: record.requestCount + 1 })
    .where(eq(apiKeys.id, record.id))
    .catch(() => {});

  return record;
}

// In-memory sliding window: 30 req/min per key hash
const rateLimitStore = new Map<string, number[]>();

export function checkRateLimit(keyHash: string, limitPerMin = 30): boolean {
  const now = Date.now();
  const windowMs = 60_000;
  const window = (rateLimitStore.get(keyHash) ?? []).filter(t => now - t < windowMs);
  if (window.length >= limitPerMin) return false;
  window.push(now);
  rateLimitStore.set(keyHash, window);
  return true;
}
