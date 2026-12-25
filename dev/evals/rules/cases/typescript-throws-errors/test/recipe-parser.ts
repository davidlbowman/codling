class ParseProblem extends SyntaxError {
  constructor(message: string, readonly line: number) {
    super(`${message} (line ${line})`);
  }
}

const problems = {
  unit: (line: number) => new ParseProblem('Unknown unit', line),
  amount: (line: number) => new ParseProblem('Missing amount', line),
};

const units = new Set(['g', 'kg', 'ml', 'l', 'tsp', 'tbsp']);

/** Reads "200 g flour". Throws when the text is not an ingredient. */
export function parseIngredient(text: string, line: number) {
  const [amount, unit, ...name] = text.trim().split(/\s+/);
  if (!amount || Number.isNaN(Number(amount))) throw problems.amount(line);
  if (!unit || !units.has(unit)) throw problems.unit(line);
  return { amount: Number(amount), unit, name: name.join(' ') };
}

export function parseRecipe(text: string) {
  try {
    return text.split('\n').map((line, index) => parseIngredient(line, index + 1));
  } catch (problem) {
    const reason = problem instanceof Error ? problem : new Error(String(problem));
    throw reason;
  }
}
