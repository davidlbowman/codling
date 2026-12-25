export interface Track {
	id: number;
	title: string;
	seconds: number;
}

type Filter = (track: Track) => boolean;

/** A small query builder for lists in memory. There is no SQL and no database behind it. */
export class Query {
	private filters: Filter[] = [];
	private count = Number.POSITIVE_INFINITY;

	constructor(private readonly tracks: readonly Track[]) {}

	static select(tracks: readonly Track[]): Query {
		return new Query(tracks);
	}

	where(filter: Filter): this {
		this.filters.push(filter);
		return this;
	}

	limit(count: number): this {
		this.count = count;
		return this;
	}

	execute(): Track[] {
		return this.tracks.filter((track) => this.filters.every((filter) => filter(track))).slice(0, this.count);
	}
}

export const findMany = (tracks: Track[], title: string) =>
	Query.select(tracks).where((track) => track.title.includes(title)).limit(50).execute();
