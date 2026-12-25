import { Dispatch, Reducer } from "react"; //~
import { Question } from "./question"; //~
import { shuffle } from "./shuffle";

export type State = { questions: Question[]; index: number; score: number };

export type Action =
	| { type: "start"; questions: Question[]; seed: number }
	| { type: "answer"; choice: number };

export const quizReducer: Reducer<State, Action> = (state, action) => {
	switch (action.type) {
		case "start":
			return { questions: shuffle(action.questions, action.seed), index: 0, score: 0 };
		case "answer": {
			const right = state.questions[state.index]?.answer === action.choice;
			return { ...state, index: state.index + 1, score: state.score + (right ? 1 : 0) };
		}
	}
};

export const answer = (dispatch: Dispatch<Action>) => (choice: number) =>
	dispatch({ type: "answer", choice });
