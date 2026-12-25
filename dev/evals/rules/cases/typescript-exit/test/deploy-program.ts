import { Command, InvalidArgumentError } from "commander";

const parsePercent = (text: string): number => {
	const value = Number(text);
	if (!(value > 0 && value <= 100)) throw new InvalidArgumentError("1 to 100");
	return value;
};

export function deployProgram(deploy: (stage: string, percent: number) => Promise<boolean>) {
	const program = new Command("deploy")
		.argument("<stage>")
		.option("--percent <n>", "how many see it", parsePercent, 100);

	program.action(async (stage: string, { percent }: { percent: number }) => {
		if (stage !== "test" && stage !== "live") {
			program.error(`There is no stage called ${stage}`, { exitCode: 64 }); //~
		}
		if (!(await deploy(stage, percent))) {
			process["exit"](1); //~
		}
	});

	return program;
}
