export interface Message {
	id: number;
	body: string;
}

type Load = (id: number) => Promise<Message>;

/** Keeps messages, so not every click means another fetch("/api/messages"). */
export class MessageCache {
	private readonly messages = new Map<number, Promise<Message>>();

	constructor(private readonly load: Load) {}

	get(id: number): Promise<Message> {
		const known = this.messages.get(id);
		if (known) return known;
		const loading = this.load(id);
		this.messages.set(id, loading);
		return loading;
	}

	async fetch(ids: number[]): Promise<Message[]> {
		return Promise.all(ids.map((id) => this.get(id)));
	}

	delete(id: number): boolean {
		return this.messages.delete(id);
	}
}

export async function unread(cache: MessageCache, ids: number[]): Promise<number> {
	const messages = await cache.fetch(ids);
	return messages.filter((message) => message.body.length > 0).length;
}
