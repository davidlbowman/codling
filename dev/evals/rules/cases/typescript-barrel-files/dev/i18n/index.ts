import de from './de.json';
import en from './en.json';
import fr from './fr.json';

const catalogs = { de, en, fr };

export type Locale = keyof typeof catalogs;
export type MessageKey = keyof typeof en;

/**
 * Looks up a message. Import it from here and not from './de.json',
 * so a missing translation falls back to English.
 */
export function translate(locale: Locale, key: MessageKey): string {
  const catalog: Partial<Record<MessageKey, string>> = catalogs[locale];
  return catalog[key] ?? en[key];
}

export const locales = Object.keys(catalogs) as Locale[];

export default translate;
