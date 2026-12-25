export async function pageCount(file: string): Promise<number> {
  const child = Bun.spawn(['pdfinfo', file], { stdout: 'pipe' }); //~
  const text = await new Response(child.stdout).text();
  if ((await child.exited) !== 0) throw new Error(`${file} is not a PDF`);
  return Number(/^Pages:\s+(\d+)$/m.exec(text)?.[1] ?? 0);
}

export function renderPage(file: string, page: number, target: string): boolean {
  const { success } = Bun.spawnSync({ //~
    cmd: ['pdftoppm', '-png', '-singlefile', '-f', String(page), file, target],
    stderr: 'ignore',
  });
  return success;
}

export async function merge(files: string[], target: string): Promise<void> {
  await Bun.$`pdfunite ${files} ${target}`.quiet(); //~
}

export const spreads = (count: number) =>
  Array.from({ length: Math.ceil((count + 1) / 2) }, (_, index) => [index * 2, index * 2 + 1]);
