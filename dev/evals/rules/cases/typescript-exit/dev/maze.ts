type Cell = 'wall' | 'floor' | 'exit';

export interface Position {
	x: number;
	y: number;
}

export class Maze {
	constructor(private readonly cells: Cell[][]) {}

	/** Finds the way out. Does not call process.exit() when there is none, it returns undefined. */
	exit(from: Position): Position | undefined {
		const seen = new Set<string>();
		const open = [from];
		for (const at of open) {
			const key = `${at.x},${at.y}`;
			const cell = this.cells[at.y]?.[at.x];
			if (seen.has(key) || cell === undefined || cell === "wall") continue;
			if (cell === "exit") return at;
			seen.add(key);
			open.push({ x: at.x + 1, y: at.y }, { x: at.x - 1, y: at.y });
			open.push({ x: at.x, y: at.y + 1 }, { x: at.x, y: at.y - 1 });
		}
		return undefined;
	}
}

export function abort(maze: Maze, from: Position): string {
	const process = { exit: (at: Position) => maze.exit(at) };
	return process.exit(from) ? "There is a way" : "No way out";
}
