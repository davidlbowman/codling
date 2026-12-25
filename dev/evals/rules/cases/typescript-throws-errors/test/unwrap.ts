export type Result<T, E extends Error = Error> =
	| { ok: true; value: T }
	| { ok: false; error: E };

export const ok = <T>(value: T): Result<T, never> => ({ ok: true, value });
export const err = <E extends Error>(error: E): Result<never, E> => ({ ok: false, error });

export function unwrap<T>(result: Result<T>): T {
	if (!result.ok) throw result.error;
	return result.value;
}

export async function unwrapAll<T>(results: Array<Promise<Result<T>>>): Promise<T[]> {
	const settled = await Promise.all(results);
	const errors = settled.flatMap((result) => (result.ok ? [] : [result.error]));
	if (errors.length > 0) {
		throw errors.length === 1 ? errors[0] : new AggregateError(errors, "Several things failed");
	}
	return settled.map(unwrap);
}

export function expectOk<T>(result: Result<T>, rejected = "rejected"): T {
	if (result.ok) return result.value;
	throw new Error(rejected, { cause: result.error });
}
