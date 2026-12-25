export const buildInfo = {
  commit: Bun.env.GIT_COMMIT ?? 'unknown', //~
  builtBy: Bun.env['BUILD_USER'], //~
  runtime: `Bun ${Bun.version}`,
};

export function banner(): string {
  const { commit, builtBy, runtime } = buildInfo;
  return [`commit ${commit.slice(0, 7)}`, builtBy && `by ${builtBy}`, runtime]
    .filter(Boolean)
    .join(' · ');
}

export async function gitCommit(): Promise<string> {
  const output = await Bun.$`git rev-parse HEAD`.env({ GIT_DIR: '/srv/app/.git' }).text();
  return output.trim();
}

export const colors = (stream: { isTTY?: boolean }) =>
  Boolean(stream.isTTY) && Reflect.get(process.env, 'NO_COLOR') === undefined; //~
