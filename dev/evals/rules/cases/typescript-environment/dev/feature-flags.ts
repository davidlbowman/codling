type Env = Readonly<Record<string, string | undefined>>;

export interface Flags {
	newCheckout: boolean;
	darkMode: boolean;
}

const truthy = new Set(["1", "true", "on"]);

/** Reads FLAG_NEW_CHECKOUT and so on. Callers hand in process.env, or a plain object. */
export function readFlags(env: Env): Flags {
	return {
		newCheckout: truthy.has(env.FLAG_NEW_CHECKOUT ?? ""),
		darkMode: truthy.has(env.FLAG_DARK_MODE ?? ""),
	};
}

export class Environment {
	constructor(readonly env: "staging" | "production") {}

	get isLive(): boolean {
		return this.env === "production";
	}
}

export const describeFlags = (flags: Flags) =>
	Object.entries(flags)
		.map(([name, on]) => `${name}: ${on ? "on" : "off"}`)
		.join(", ");
