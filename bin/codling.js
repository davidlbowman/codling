#!/usr/bin/env node
const { version } = require("../package.json");

if (process.argv.includes("--version")) {
  console.log(version);
} else {
  console.log(`
    .-"-.
   /     \\
  |  . .  |   codling ${version}
   \\     /    Your egg hasn't hatched yet.
    '---'

Codling is in early development and doesn't analyze code yet.
`);
}
