import chalk from "chalk";
import { Console } from "node:console";
import { createWriteStream } from "node:fs";

const screen = new Console({ stdout: process.stdout, stderr: process.stderr }); //?
const file = new Console(createWriteStream("harvest.log"));

export interface Harvest {
	field: string;
	tons: number;
}

export function reportHarvest(harvests: Harvest[]): void {
	screen.group(chalk.bold("Harvest")); //~
	for (const { field, tons } of harvests) {
		const color = tons < 2 ? chalk.red : chalk.green;
		screen.log(`${field}: ${color(tons.toFixed(1))} t`); //~
		file.log(`${field}\t${tons}`);
	}
	screen.groupEnd(); //?
}

export const total = (harvests: Harvest[]) =>
	chalk.underline(`${harvests.reduce((sum, { tons }) => sum + tons, 0)} t`);
