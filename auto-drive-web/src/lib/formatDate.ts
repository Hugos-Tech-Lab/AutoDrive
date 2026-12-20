import type { Locale } from '$lib/Locale.js';

/**
 * Every date on the site is shown as day/month/year with the month as a
 * word, e.g. 28/Oct/26, so day and month can never be mixed up. Never show
 * an all-number date like 10/28/2026.
 */
const MONTHS: Record<Locale, string[]> = {
	eng: ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'],
	cze: ['led', 'úno', 'bře', 'dub', 'kvě', 'čvn', 'čvc', 'srp', 'zář', 'říj', 'lis', 'pro'],
	ukr: ['січ', 'лют', 'бер', 'кві', 'тра', 'чер', 'лип', 'сер', 'вер', 'жов', 'лис', 'гру']
};

/** A date as 28/Oct/26, in the visitor's time zone. */
export function formatDate(date: Date | string | number, locale: string): string {
	const d = new Date(date);
	const months = MONTHS[locale as Locale] ?? MONTHS.eng;
	const day = String(d.getDate()).padStart(2, '0');
	const year = String(d.getFullYear() % 100).padStart(2, '0');
	return `${day}/${months[d.getMonth()]}/${year}`;
}
