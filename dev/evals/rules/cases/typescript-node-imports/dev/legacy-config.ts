import fs = require('fs'); //~
import nodePath = require('node:path');

const { homedir } = require('os') as typeof import('node:os'); //~
const ini = require('ini') as { parse(text: string): Record<string, unknown> };

interface Config {
  [section: string]: unknown;
}

function read(file: string): Config {
  if (!fs.existsSync(file)) return {};
  return ini.parse(fs.readFileSync(file, 'utf8'));
}

function load(name: string): Config {
  return {
    ...read(nodePath.join('/etc', `${name}.ini`)),
    ...read(nodePath.join(homedir(), `.${name}rc`)),
  };
}

export = load;
