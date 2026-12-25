export function arrival(departure: Temporal.ZonedDateTime, hours: number, zone: string) {
	return departure.add({ hours }).withTimeZone(zone);
}

export function boardingCloses(departure: Temporal.ZonedDateTime): string {
	const left = Temporal.Now.instant().until(departure.toInstant()); //~
	const minutes = Math.trunc(left.total("minutes")) - 20;
	return minutes > 0 ? `Boarding closes in ${minutes} minutes` : "Boarding is closed";
}

export function isDomestic(from: string, to: string): boolean {
	return from.slice(0, 2) === to.slice(0, 2);
}

export function checkInOpens(departure: Temporal.ZonedDateTime): Temporal.PlainDate {
	return departure.toPlainDate().subtract({ days: 1 });
}

const { plainDateISO: today } = Temporal.Now; //?

export function leavesToday(departure: Temporal.ZonedDateTime): boolean {
	return departure.toPlainDate().equals(today(departure.timeZoneId)); //~
}
