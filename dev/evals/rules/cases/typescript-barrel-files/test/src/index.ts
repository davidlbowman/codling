export { readScore } from "./score/read-score";
export { transpose } from "./score/transpose";
export type { Bar, Note, Score } from "./score/types";
export { play } from "./playback/play";
export type { Instrument } from "./playback/instruments";

export const PITCHES = [
	"C",
	"D",
	"E",
	"F",
	"G",
	"A",
	"B",
] as const;

export type Pitch = (typeof PITCHES)[number];
