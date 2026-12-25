const variables = process.env; //~

const answers: Record<string, boolean> = { '0': false, '1': true, no: false, yes: true };

export type Reason = 'asked-not-to' | 'running-in-ci' | 'allowed';

export function telemetry(): Reason {
  if ('DO_NOT_TRACK' in process.env) return 'asked-not-to'; //~
  const answer = variables.ORCHARD_TELEMETRY; //?
  if (answer !== undefined && answers[answer] === false) return 'asked-not-to';
  return isCi() ? 'running-in-ci' : 'allowed';
}

function isCi(): boolean {
  return ['CI', 'GITHUB_ACTIONS', 'BUILDKITE'].some((name) => Boolean(process.env[name])); //~
}

export function explain(reason: Reason): string {
  switch (reason) {
    case 'asked-not-to':
      return 'You turned it off with ORCHARD_TELEMETRY=0 or process.env.DO_NOT_TRACK.';
    case 'running-in-ci':
      return 'It is always off in CI.';
    case 'allowed':
      return 'Thank you!';
  }
}
