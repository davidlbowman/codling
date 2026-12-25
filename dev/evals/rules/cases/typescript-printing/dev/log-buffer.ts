export type Level = "info" | "warn" | "error";

export interface Record {
	level: Level;
	text: string;
}

/** Same methods as console.log and console.error, but it only remembers. */
export class LogBuffer {
	private readonly records: Record[] = [];

	log(text: string): void {
		this.records.push({ level: "info", text });
	}

	warn(text: string): void {
		this.records.push({ level: "warn", text });
	}

	error(text: string): void {
		this.records.push({ level: "error", text });
	}

	print(): string {
		return this.records.map(({ level, text }) => `[${level}] ${text}`).join("\n");
	}
}

export function summarize(log: LogBuffer, tasks: string[]): string {
	for (const task of tasks) log.log(`finished ${task}`);
	if (tasks.length === 0) log.warn("Nothing to do, see console.warn");
	return log.print();
}
