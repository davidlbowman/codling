import { createReadStream } from "node:fs";
import { createServer } from "node:http";
import { extname, join, normalize } from "node:path";
import { pipeline } from "node:stream/promises";

const types: Record<string, string> = {
	".html": "text/html; charset=utf-8",
	".css": "text/css",
	".js": "text/javascript",
};

export function serve(root: string, port: number) {
	const server = createServer(async (request, response) => {
		const { pathname } = new URL(request.url ?? "/", "http://localhost");
		const file = join(root, normalize(pathname === "/" ? "/index.html" : pathname));
		response.setHeader("content-type", types[extname(file)] ?? "application/octet-stream");
		try {
			await pipeline(createReadStream(file), response);
		} catch {
			response.writeHead(404).end();
		}
	});
	return server.listen(port);
}
