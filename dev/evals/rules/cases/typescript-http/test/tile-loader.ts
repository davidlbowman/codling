import { Agent, request, setGlobalDispatcher } from "undici";

setGlobalDispatcher(new Agent({ connections: 8, pipelining: 1 })); //~

export interface Tile {
	x: number;
	y: number;
	zoom: number;
}

const addressOf = ({ x, y, zoom }: Tile) => `https://tiles.example.com/${zoom}/${x}/${y}.pbf`;

export async function loadTile(tile: Tile): Promise<Uint8Array | undefined> {
	const { statusCode, body } = await request(addressOf(tile), { headersTimeout: 3_000 }); //~
	if (statusCode === 204) return undefined;
	if (statusCode !== 200) throw new Error(`${addressOf(tile)} answered with ${statusCode}`);
	return new Uint8Array(await body.arrayBuffer());
}

export function around({ x, y, zoom }: Tile): Tile[] {
	const steps = [-1, 0, 1];
	return steps.flatMap((dx) => steps.map((dy) => ({ x: x + dx, y: y + dy, zoom })));
}
