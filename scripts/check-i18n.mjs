import { readFile } from "node:fs/promises";

const directory = new URL("../crates/monocode-gpui/assets/i18n/", import.meta.url);

async function readKeys(locale) {
  const file = new URL(`${locale}.json`, directory);
  const entries = JSON.parse(await readFile(file, "utf8"));
  if (!entries || Array.isArray(entries) || typeof entries !== "object" ||
      !Object.values(entries).every((value) => typeof value === "string")) {
    throw new Error(`${locale}.json must contain a flat dictionary of strings`);
  }
  return new Set(Object.keys(entries));
}

try {
  const en = await readKeys("en");
  const zh = await readKeys("zh-CN");
  for (const [locale, keys, expected] of [["zh-CN", zh, en], ["en", en, zh]]) {
    const missing = [...expected].filter((key) => !keys.has(key)).sort();
    if (missing.length) {
      console.error(`Missing from ${locale}.json: ${missing.join(", ")}`);
      process.exitCode = 1;
    }
  }
  if (!process.exitCode) console.log(`i18n OK: ${en.size} matching keys`);
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
