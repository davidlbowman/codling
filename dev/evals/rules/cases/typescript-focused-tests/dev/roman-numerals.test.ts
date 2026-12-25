import { describe, expect, test } from "vitest";
import { fromRoman, toRoman } from "./roman-numerals";

const pairs: Array<[number, string]> = [
	[1, "I"],
	[4, "IV"],
	[9, "IX"],
	[1994, "MCMXCIV"],
];

describe("toRoman", () => {
	test.each(pairs)("writes %i as %s", (value, roman) => {
		expect(toRoman(value)).toBe(roman);
	});
});

describe("fromRoman", () => {
	test.only.each(pairs)("reads %i from %s", (value, roman) => { //~
		expect(fromRoman(roman)).toBe(value);
	});

	test("refuses IIII", () => {
		expect(() => fromRoman("IIII")).toThrow("IIII");
	});
});
