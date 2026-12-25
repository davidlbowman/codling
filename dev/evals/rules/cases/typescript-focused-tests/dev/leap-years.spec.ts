import { isLeapYear, daysInMonth } from "../src/calendar";

describe("isLeapYear", () => {
  fit("knows that 2000 was one", () => { //~
    expect(isLeapYear(2000)).toBe(true);
  });

  it("knows that 1900 was not", () => {
    expect(isLeapYear(1900)).toBe(false);
  });
});

fdescribe("daysInMonth", () => { //~
  it("gives February 29 days in 2024", () => {
    expect(daysInMonth(2024, 2)).toBe(29);
  });

  xit("throws for month 13", () => {
    expect(() => daysInMonth(2024, 13)).toThrow();
  });
});
