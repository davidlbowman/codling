import * as fs from "node:fs/promises";
import { promisify } from "node:util";
import zlib from "node:zlib";
import { DatabaseSync } from "node:sqlite";

const gzip = promisify(zlib.gzip);
const modules = ["fs", "util", "zlib"] as const;

export type ModuleName = (typeof modules)[number];

export async function writeReport(database: string, target: string) {
  const db = new DatabaseSync(database, { readOnly: true });
  const rows = db.prepare("select path, url, os from visits").all();
  const text = rows.map((row) => Object.values(row).join("\t")).join("\n");
  await fs.writeFile(target, await gzip(text));
  return `Wrote ${rows.length} rows from "${database}" with ${modules.join(", ")}`;
}
