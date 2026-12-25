export interface Event {
  id: string;
  title: string;
}

export interface Calendar {
  list(): Promise<Event[]>;
  add(event: Event): Promise<void>;
}

export async function sync(from: Calendar, to: Calendar): Promise<number> {
  const [source, target] = await Promise.all([from.list(), to.list()]);
  const known = new Set(target.map((event) => event.id));
  let added = 0;
  for (const event of source) {
    if (known.has(event.id)) continue;
    try {
      await to.add(event);
      added += 1;
    } catch (error) {
      console.error('Could not add', event.title, error); //~
    }
  }
  console.log(`Added ${added} of ${source.length} events`); //~
  return added;
}
