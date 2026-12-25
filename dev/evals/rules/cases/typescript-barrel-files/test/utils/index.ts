export * as arrays from "./arrays"; //~
export * as dates from "./dates"; //~
export * as strings from "./strings"; //~

export const noop = () => {};

export const identity = <T>(value: T): T => value;

export function assertNever(value: never): never {
	throw new Error(`Unexpected value: ${JSON.stringify(value)}`);
}

export function clamp(value: number, low: number, high: number) {
	return Math.min(high, Math.max(low, value));
}
