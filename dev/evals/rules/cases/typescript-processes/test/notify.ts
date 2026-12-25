import childProcess from 'node:child_process';
import { simpleGit } from 'simple-git';

const { platform } = process;

type Start = typeof childProcess.spawn;

const commands: Partial<Record<NodeJS.Platform, (text: string) => [string, string[]]>> = {
  darwin: (text) => ['osascript', ['-e', `display notification ${JSON.stringify(text)}`]],
  linux: (text) => ['notify-send', ['Kiln', text]],
};

export function notify(text: string, start: Start = childProcess.spawn): void { //?
  const command = commands[platform]?.(text);
  if (command) start(...command, { detached: true, stdio: 'ignore' }).unref(); //~
}

export async function notifyAboutCommits(folder: string): Promise<void> {
  const { all } = await simpleGit(folder).log({ maxCount: 5 }); //?
  notify(`${all.length} new commits`);
}

export function beep(): void {
  void import('node:child_process').then(({ exec }) => exec('paplay bell.ogg')); //~
}
