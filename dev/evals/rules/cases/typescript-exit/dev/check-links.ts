import { exit as quit, exitCode } from 'node:process';

export interface Link {
  from: string;
  to: string;
}

const describe = ({ from, to }: Link) => `${from}: ${to} does not exist`;

export function checkLinks(links: Link[], pages: ReadonlySet<string>): void {
  const broken = links.filter((link) => !pages.has(link.to));
  for (const link of broken) console.warn(describe(link));
  if (broken.length > 0) quit(broken.length > 100 ? 2 : 1); //~
}

export function assertPages(pages: ReadonlySet<string>): void {
  pages.size > 0 || quit(3); //~
}

export const failedBefore = () => exitCode !== undefined && exitCode !== 0;
