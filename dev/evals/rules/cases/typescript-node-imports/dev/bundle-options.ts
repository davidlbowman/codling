import type { BuildOptions } from 'esbuild';
import { builtinModules } from 'node:module';

const external = ['fs', 'path', 'crypto', 'node:fs', 'electron'];

export function optionsFor(entry: string, browser: boolean): BuildOptions {
  if (browser) {
    return {
      entryPoints: [entry],
      platform: 'browser',
      bundle: true,
      alias: { stream: 'readable-stream', path: 'path-browserify' },
    };
  }
  return {
    entryPoints: [entry],
    platform: 'node',
    bundle: true,
    external: [...external, ...builtinModules],
    banner: {
      js: `import { createRequire } from 'module'; const require = createRequire(import.meta.url);`,
    },
  };
}
