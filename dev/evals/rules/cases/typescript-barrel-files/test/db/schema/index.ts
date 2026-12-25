import * as animals from './animals';
import * as shelters from './shelters';
import * as adoptions from './adoptions';
import { relations } from 'drizzle-orm';

export { animals, shelters, adoptions }; //~

export const animalRelations = relations(animals.table, ({ one, many }) => ({
  shelter: one(shelters.table, {
    fields: [animals.table.shelterId],
    references: [shelters.table.id],
  }),
  adoptions: many(adoptions.table),
}));

export const adoptionRelations = relations(adoptions.table, ({ one }) => ({
  animal: one(animals.table, {
    fields: [adoptions.table.animalId],
    references: [animals.table.id],
  }),
}));
