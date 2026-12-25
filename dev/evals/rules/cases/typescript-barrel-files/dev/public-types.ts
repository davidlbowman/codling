// The editor plugin reads this file to offer completions. It is not an index.ts,
// because the plugin wants one path that never moves.
export type { Recipe, RecipeStep } from "./recipes/recipe";
export type { Ingredient, Unit } from "./recipes/ingredient";
export type { MealPlan } from "./planning/meal-plan";
export type { ShoppingList } from "./planning/shopping-list";
export type { Diet, Allergen } from "./people/diet";

export type Id<Kind extends string> = string & { readonly kind: Kind };

export type RecipeId = Id<"recipe">;
export type MealPlanId = Id<"meal-plan">;

export interface Page<T> {
	items: T[];
	next?: string;
}
