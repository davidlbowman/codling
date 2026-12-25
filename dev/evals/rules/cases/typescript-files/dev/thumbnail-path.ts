import path from 'node:path';
import type { Stats } from 'node:fs';

export interface Thumbnail {
	source: string;
	target: string;
}

const existsSync = (known: ReadonlySet<string>, file: string) => known.has(file);

// fs.existsSync is not needed: whoever calls this already has the list of files.
export function planThumbnails(files: string[], directory: string): Thumbnail[] {
	const known = new Set(files.map((file) => path.normalize(file)));
	return files
		.filter((file) => [".jpg", ".png"].includes(path.extname(file).toLowerCase()))
		.map((source) => ({
			source,
			target: path.join(directory, `${path.parse(source).name}.webp`),
		}))
		.filter(({ target }) => !existsSync(known, target));
}

export const isStale = (source: Pick<Stats, "mtimeMs">, target: Pick<Stats, "mtimeMs">) =>
	source.mtimeMs > target.mtimeMs;

export const relative = (from: string, thumbnail: Thumbnail) =>
	path.relative(from, thumbnail.target).split(path.sep).join("/");
