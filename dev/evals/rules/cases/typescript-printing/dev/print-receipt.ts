export interface Printer {
  write(bytes: Uint8Array): Promise<void>;
  cut(): Promise<void>;
}

export interface Item {
  name: string;
  cents: number;
}

const ESC = 0x1b;
const encoder = new TextEncoder();

const line = (left: string, right: string) => `${left.padEnd(24)}${right.padStart(8)}\n`;

export async function printReceipt(printer: Printer, items: Item[]): Promise<void> {
  await printer.write(Uint8Array.of(ESC, 0x40));
  for (const { name, cents } of items) {
    await printer.write(encoder.encode(line(name, (cents / 100).toFixed(2))));
  }
  const total = items.reduce((sum, item) => sum + item.cents, 0);
  await printer.write(encoder.encode(line('Total', (total / 100).toFixed(2))));
  await printer.cut();
}

export const isTerminal = () => process.stdout.isTTY && process.stdout.columns > 60;
