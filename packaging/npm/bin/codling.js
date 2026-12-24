#!/usr/bin/env node
const { spawnSync } = require("node:child_process");
const { existsSync } = require("node:fs");
const { join } = require("node:path");

const platform = `${process.platform}-${process.arch}`;
const name = process.platform === "win32" ? "codling.exe" : "codling";
const binary = join(__dirname, "..", "binaries", platform, name);

if (!existsSync(binary)) {
  console.error(`codling has no build for ${platform} yet.`);
  console.error("You can build it with Rust: https://github.com/davidlbowman/codling");
  process.exit(1);
}

const result = spawnSync(binary, process.argv.slice(2), { stdio: "inherit" });
if (result.error) {
  console.error(`codling could not start: ${result.error.message}`);
}
process.exit(result.status ?? 1);
