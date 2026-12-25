import { Queue, Worker, Job } from 'bullmq'; //~
import { Redis } from 'ioredis'; //~
import { Language } from './language';
import { Glossary } from './glossary'; //?
import { translate } from './translate';

export { Glossary };

interface Batch {
  texts: string[];
  target: string;
}

export function translationQueue(connection: Redis): Queue<Batch> {
  return new Queue<Batch>('translations', { connection });
}

export function translationWorker(connection: Redis, glossary: Map<string, string>) {
  return new Worker<Batch, string[]>(
    'translations',
    async (job: Job<Batch>) => {
      const language = Language.parse(job.data.target);
      await job.updateProgress(10);
      return Promise.all(job.data.texts.map((text) => translate(text, language, glossary)));
    },
    { connection, concurrency: 4 },
  );
}
