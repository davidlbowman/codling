const secret = Deno.env.get("WEBHOOK_SECRET"); //~

export async function signature(body: string): Promise<string> {
	if (!secret) throw new Error("WEBHOOK_SECRET is missing");
	const key = await crypto.subtle.importKey(
		"raw",
		new TextEncoder().encode(secret),
		{ name: "HMAC", hash: "SHA-256" },
		false,
		["sign"],
	);
	const bytes = await crypto.subtle.sign("HMAC", key, new TextEncoder().encode(body));
	return Array.from(new Uint8Array(bytes), (byte) => byte.toString(16).padStart(2, "0")).join("");
}

export const allowed = (name: string) =>
	Deno.env.has(`ALLOW_${name.toUpperCase()}`); //~

export function describe(): string {
	return `Runs on Deno ${Deno.version.deno}, needs --allow-env=WEBHOOK_SECRET`;
}
