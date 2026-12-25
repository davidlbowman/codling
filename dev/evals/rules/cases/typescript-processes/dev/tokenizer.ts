export interface Token {
	kind: "number" | "word" | "symbol";
	text: string;
	at: number;
}

const PATTERN = /(?<number>\d+(?:\.\d+)?)|(?<word>[a-z_]\w*)|(?<symbol>[^\s\w])/giy;

/** Splits a formula into tokens. exec() moves lastIndex, so do not share the pattern. */
export function tokenize(formula: string): Token[] {
	const pattern = new RegExp(PATTERN);
	const tokens: Token[] = [];
	while (pattern.lastIndex < formula.length) {
		if (/\s/.test(formula[pattern.lastIndex] ?? "")) {
			pattern.lastIndex += 1;
			continue;
		}
		const match = pattern.exec(formula);
		if (!match?.groups) throw new SyntaxError(`Cannot read "${formula}"`);
		const [kind, text] = Object.entries(match.groups).find(([, value]) => value) ?? [];
		tokens.push({ kind: kind as Token["kind"], text: text ?? "", at: match.index });
	}
	return tokens;
}
