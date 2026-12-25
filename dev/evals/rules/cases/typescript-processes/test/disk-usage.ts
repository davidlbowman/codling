interface Usage {
  path: string;
  kilobytes: number;
}

const decoder = new TextDecoder();

export async function usage(path: string): Promise<Usage[]> {
  const command = new Deno.Command('du', { args: ['-k', '-d', '1', path] }); //?
  const { success, stdout, stderr } = await command.output(); //~
  if (!success) throw new Error(decoder.decode(stderr));
  return parse(decoder.decode(stdout));
}

export function parse(output: string): Usage[] {
  return output
    .trimEnd()
    .split('\n')
    .map((line) => {
      const [size = '0', path = ''] = line.split('\t');
      return { path, kilobytes: Number(size) };
    });
}

export const largest = (usages: Usage[]) =>
  usages.reduce((a, b) => (b.kilobytes > a.kilobytes ? b : a));
