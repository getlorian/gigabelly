/** Locales for numbers and dates in the English interface. The Turkish one uses `tr-TR`. */

/** Number format of the user's language, always with the digits 0 to 9. */
export const numbersFor = (language: string) => new Intl.Locale(language, { numberingSystem: 'latn' }).toString();

/** English month names in the order usual in the user's region. */
export function datesFor(language: string): string {
  const region = new Intl.Locale(language).maximize().region ?? 'US';
  if (region === 'US') return 'en-US';
  // Regions without English data of their own would fall back to the US order.
  const known = new Intl.DateTimeFormat(`en-${region}`).resolvedOptions().locale;
  return known === 'en' || known === 'en-US' ? 'en-001' : known;
}
