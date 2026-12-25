export class PaymentError extends Error {
	override name = "PaymentError";

	constructor(
		readonly code: "declined" | "expired" | "unreachable",
		options?: ErrorOptions,
	) {
		super(`The payment failed: ${code}`, options);
	}
}

const declined = () => new PaymentError("declined");

export async function charge(send: () => Promise<{ status: string }>): Promise<void> {
	let result: { status: string };
	try {
		result = await send();
	} catch (error) {
		if (error instanceof PaymentError) throw error;
		throw new PaymentError("unreachable", { cause: error });
	}
	if (result.status === "expired") throw new PaymentError("expired");
	// Do not throw "declined" as text here, callers look at the code.
	if (result.status !== "paid") throw declined();
}

export function refuse(): Promise<never> {
	return Promise.reject(new PaymentError("declined"));
}
