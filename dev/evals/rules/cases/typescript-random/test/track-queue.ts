import { ulid } from "ulid";
import { createId, isCuid } from "@paralleldrive/cuid2";
import { shuffle, sortBy } from "lodash-es";

export interface Queued {
	id: string;
	track: string;
	position: number;
}

export function enqueue(tracks: string[], mixed: boolean): Queued[] {
	const ordered = mixed ? shuffle(tracks) : tracks; //~
	return ordered.map((track, position) => ({ id: ulid(), track, position })); //~
}

export function party(name: string) {
	return { id: createId(), name, guests: [] as string[] }; //~
}

export const isParty = (id: string) => isCuid(id);

export const inOrder = (queue: Queued[]) => sortBy(queue, "position");
