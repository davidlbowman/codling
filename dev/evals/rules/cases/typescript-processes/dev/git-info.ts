import { execSync } from 'node:child_process';
import * as cp from 'node:child_process';

export interface GitInfo {
  branch: string;
  commit: string;
  dirty: boolean;
}

const git = (args: string) => execSync(`git ${args}`, { encoding: 'utf8' }).trim(); //~

export function gitInfo(): GitInfo {
  return {
    branch: git('branch --show-current'),
    commit: git('rev-parse HEAD'),
    dirty: git('status --porcelain') !== '',
  };
}

export function hasGit(): boolean {
  return cp.spawnSync('git', ['--version']).status === 0; //~
}

export const short = ({ commit }: GitInfo) => commit.slice(0, 8);
