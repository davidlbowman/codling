import type { Knex } from 'knex';

interface Opened {
	issue: number;
	opened: number;
}

export async function openedPerIssue(knex: Knex): Promise<Opened[]> {
	return knex("opens") //~
		.select("issue")
		.countDistinct({ opened: "reader" })
		.groupBy("issue");
}

export async function forget(knex: Knex, reader: string): Promise<void> {
	await knex.transaction(async (trx) => { //~
		for (const table of ["opens", "clicks", "readers"]) {
			await trx(table).where({ reader }).delete(); //~
		}
	});
}

export const isReachable = (knex: Knex) =>
	knex.raw("select 1").then( //~
		() => true,
		() => false,
	);

export function rate({ opened }: Opened, sent: number): string {
	return sent === 0 ? "none" : `${Math.round((opened / sent) * 100)}%`;
}
