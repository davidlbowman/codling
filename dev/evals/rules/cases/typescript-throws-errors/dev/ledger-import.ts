interface Entry {
  account: string;
  cents: number;
}

type Problem = { line: number; text: string };

const fail = (line: number, text: string): never => {
  throw { line, text } satisfies Problem; //~
};

function parseLine(line: string, index: number): Entry {
  const [account, amount] = line.split(';');
  if (!account || amount === undefined) return fail(index + 1, 'two columns expected');
  const cents = Number(amount.replace(',', '')) || 0;
  return { account, cents };
}

export function parseLedger(content: string): Entry[] {
  const entries = content.trim().split('\n').map(parseLine);
  const sum = entries.reduce((total, entry) => total + entry.cents, 0);
  if (sum !== 0) {
    throw Object.assign(new Error('The ledger is not balanced'), { sum });
  }
  return entries;
}
