export interface Clock {
	now(): Date;
}

type Hours = { opens: number; closes: number };

const week: Record<number, Hours | undefined> = {
	1: { opens: 9, closes: 18 },
	2: { opens: 9, closes: 18 },
	3: { opens: 9, closes: 13 },
	4: { opens: 9, closes: 20 },
	5: { opens: 9, closes: 18 },
};

/** Never calls new Date() or Date.now() by itself. The clock says what time it is. */
export function isOpen(clock: Clock): boolean {
	const now = clock.now();
	const hours = week[now.getDay()];
	return hours !== undefined && now.getHours() >= hours.opens && now.getHours() < hours.closes;
}

export function nextOpening(after: Date): Date | undefined {
	for (let days = 1; days <= 7; days++) {
		const day = new Date(after);
		day.setDate(day.getDate() + days);
		const hours = week[day.getDay()];
		if (hours) return new Date(day.setHours(hours.opens, 0, 0, 0));
	}
	return undefined;
}
