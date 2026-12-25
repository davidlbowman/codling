import { cancel, isCancel, select, text } from '@clack/prompts';

export interface Answers {
  name: string;
  template: 'blog' | 'shop';
}

function orLeave<T>(answer: T): Exclude<T, symbol> {
  if (isCancel(answer)) {
    cancel('Nothing was created.');
    return process.exit(130); //~
  }
  return answer as Exclude<T, symbol>;
}

export async function askAnswers(): Promise<Answers> {
  const name = orLeave(await text({ message: 'What is it called?', placeholder: 'my-site' }));
  const template = orLeave(
    await select({
      message: 'What do you want to build?',
      options: [
        { value: 'blog' as const, label: 'A blog' },
        { value: 'shop' as const, label: 'A shop' },
      ],
    }),
  );
  return { name, template };
}
