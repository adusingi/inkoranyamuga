import postgres from "postgres";
import { execSync } from "child_process";
import { existsSync } from "fs";
import { resolve } from "path";

const client = postgres(
  process.env.DATABASE_URL ||
    "postgresql://postgres:postgres@db:5432/inkoranyamuga"
);

async function main() {
  try {
    const [{ n }] = await client`SELECT COUNT(*)::int AS n FROM entries`;
    await client.end();

    if (Number(n) === 0) {
      const dataPath = resolve(
        process.cwd(),
        process.env.DICTIONARY_PATH ?? "data/dictionary.json"
      );
      if (!existsSync(dataPath)) {
        console.warn(
          `DB empty and no dictionary file at ${dataPath} — skipping seed. ` +
            "Build it with pipeline/run.sh and mount it, or set DICTIONARY_PATH."
        );
        return;
      }
      console.log("DB empty — seeding dictionary data...");
      execSync("tsx /app/scripts/seed.ts", { stdio: "inherit" });
      console.log("Seed complete.");
    } else {
      console.log(`DB already has ${n} entries — skipping seed.`);
    }
  } catch (err) {
    await client.end().catch(() => {});
    console.error("Seed check error:", err);
    // Don't crash the container over a seed check failure
  }
}

main();
