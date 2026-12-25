type Invite = { email: string; team: string; usedAt?: string };

const response = (status: number, message: string) => ({ status, message });

const lookUp = (invites: Map<string, Invite>, token: string) =>
  invites.get(token) ??
  (() => {
    throw response(404, 'No such invite'); //~
  })();

export async function accept(invites: Map<string, Invite>, token: string, now: string) {
  const invite = lookUp(invites, token);
  if (invite.usedAt) throw { ...response(410, 'Already used'), at: invite.usedAt }; //~
  invite.usedAt = now;
  return invite;
}

export const acceptAll = (invites: Map<string, Invite>, tokens: string[], now: string) =>
  Promise.allSettled(tokens.map((token) => accept(invites, token, now))).then((results) => {
    const failed = results.filter((result) => result.status === 'rejected');
    return failed.length === tokens.length
      ? Promise.reject(failed.length) //~
      : results;
  });
