import type { Drawing } from "./drawing";
import { Circle, Polygon, type Shape } from "./shapes";
import { type Unit, convert } from "./units";

export function area(shape: Shape): number {
	if (shape instanceof Circle) return Math.PI * shape.radius ** 2;
	if (shape instanceof Polygon) {
		let sum = 0;
		for (const [a, b] of shape.edges()) sum += a.x * b.y - b.x * a.y;
		return Math.abs(sum) / 2;
	}
	return 0;
}

// Drawing is only a type here, so nothing of drawing.ts ends up in the worker.
export function covered(drawing: Drawing, unit: Unit): number {
	const total = drawing.shapes.map(area).reduce((sum, next) => sum + next, 0);
	return convert(total, unit);
}
