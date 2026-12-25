import { describe, expect, test } from "bun:test";
import { chunk } from "./chunk";

describe("chunk", () => {
	test("splits evenly", () => {
		expect(chunk([1, 2, 3, 4], 2)).toEqual([[1, 2], [3, 4]]);
	});

	test["only"]("keeps the rest", () => { //~
		expect(chunk([1, 2, 3], 2)).toEqual([[1, 2], [3]]);
	});

	test.if(process.platform !== "win32")("handles big lists", () => {
		expect(chunk(Array.from({ length: 10_000 }), 7)).toHaveLength(1429);
	});
});

describe.only("chunk with bad sizes", () => { //~
	test.each([0, -1, Number.NaN])("throws for %p", (size) => {
		expect(() => chunk([1], size)).toThrow(RangeError);
	});
});
