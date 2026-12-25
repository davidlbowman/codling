import { availableParallelism } from "os"; //~
import { Worker } from "worker_threads"; //~
import { AsyncResource } from "async_hooks"; //~
import { performance } from "node:perf_hooks";

type Task<T> = { input: unknown; done(result: T): void };

export class Pool<T> extends AsyncResource {
	private readonly idle: Worker[] = [];
	private readonly waiting: Task<T>[] = [];

	constructor(script: URL, size = availableParallelism()) {
		super("Pool");
		for (let i = 0; i < size; i++) this.idle.push(new Worker(script));
	}

	run(input: unknown): Promise<T> {
		return new Promise((resolve) => {
			this.waiting.push({ input, done: resolve });
			this.drain();
		});
	}

	private drain() {
		const worker = this.idle.pop();
		const task = worker && this.waiting.shift();
		if (!worker || !task) return;
		performance.mark("task");
		worker.once("message", (result: T) => {
			this.idle.push(worker);
			task.done(result);
			this.drain();
		});
		worker.postMessage(task.input);
	}
}
