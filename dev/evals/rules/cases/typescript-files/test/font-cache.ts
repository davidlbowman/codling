import { join } from "node:path";

export interface Font {
	family: string;
	weight: number;
}

const nameOf = ({ family, weight }: Font) => `${family.replaceAll(" ", "-")}-${weight}.woff2`;

export class FontCache {
	constructor(
		private readonly directory: string,
		private readonly download: (font: Font) => Promise<Blob>,
	) {}

	async load(font: Font): Promise<ArrayBuffer> {
		const file = Bun.file(join(this.directory, nameOf(font))); //?
		if (await file.exists()) return file.arrayBuffer(); //~
		const content = await this.download(font);
		await Bun.write(file, content); //~
		return content.arrayBuffer();
	}

	async names(): Promise<string[]> {
		const found = new Bun.Glob("*.woff2").scan({ cwd: this.directory }); //~
		return Array.fromAsync(found);
	}
}
