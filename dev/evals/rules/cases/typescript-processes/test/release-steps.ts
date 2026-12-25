import { $, within, cd } from "zx";

export interface Release {
	version: string;
	packages: string[];
}

export async function release({ version, packages }: Release): Promise<void> {
	const branch = (await $`git branch --show-current`).stdout.trim(); //~
	if (branch !== "main") throw new Error(`Releases come from main, not from ${branch}`);

	for (const name of packages) {
		await within(async () => {
			cd(`packages/${name}`);
			await $`npm version ${version} --no-git-tag-version`; //~
			await $({ quiet: true })`npm publish --access public`; //~
		});
	}
}

export const tag = ({ version }: Release) => `v${version}`;

export const notes = (release: Release, $: (text: string) => string) =>
	$(`${tag(release)}: ${release.packages.join(", ")}`);
