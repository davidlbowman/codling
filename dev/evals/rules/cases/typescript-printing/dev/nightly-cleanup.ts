type Remove = (id: string) => Promise<void>;

export function cleanUp(ids: string[], remove: Remove): Promise<void> {
  return Promise.all(ids.map(remove)).then(
    () => undefined,
    console.error, //~
  );
}

export async function cleanSlowly(ids: string[], remove: Remove): Promise<string[]> {
  const failed: string[] = [];
  console.time('cleanup'); //?
  for (const id of ids) {
    await remove(id).catch((reason) => {
      failed.push(id);
      globalThis.console.warn(id, reason); //~
    });
  }
  console.timeEnd('cleanup'); //~
  console.assert(failed.length < ids.length, 'nothing could be removed'); //~
  return failed;
}

export const describe = (failed: string[]) =>
  failed.length === 0 ? 'all removed' : `still there: ${failed.join(', ')}`;
