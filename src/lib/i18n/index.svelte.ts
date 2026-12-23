import { en, type MessageKey } from './en';
import { es } from './es';

export type Locale = 'en' | 'es';

export const LOCALES: { id: Locale; label: string }[] = [
  { id: 'es', label: 'Español' },
  { id: 'en', label: 'English' },
];

const STORAGE_KEY = 'limusc:locale';
const dictionaries: Record<Locale, Record<MessageKey, string>> = { en, es };

function detectLocale(): Locale {
  try {
    const saved = localStorage.getItem(STORAGE_KEY);
    if (saved === 'en' || saved === 'es') return saved;
  } catch {
    // storage unavailable
  }
  const nav = typeof navigator !== 'undefined' ? navigator.language : 'es';
  return nav.toLowerCase().startsWith('en') ? 'en' : 'es';
}

class I18nStore {
  locale = $state<Locale>(detectLocale());

  constructor() {
    this.syncDocument();
  }

  setLocale(next: Locale) {
    this.locale = next;
    try {
      localStorage.setItem(STORAGE_KEY, next);
    } catch {
      // ignore
    }
    this.syncDocument();
  }

  private syncDocument() {
    if (typeof document !== 'undefined') {
      document.documentElement.lang = this.locale;
    }
  }

  /**
   * Translate a key. When `params.count` is a number, `${key}_one` / `${key}_other`
   * are selected through Intl.PluralRules.
   */
  t = (key: MessageKey | string, params?: Record<string, string | number>): string => {
    const dict = dictionaries[this.locale];
    let template: string | undefined;
    if (typeof params?.count === 'number') {
      const form = new Intl.PluralRules(this.locale).select(params.count) === 'one' ? 'one' : 'other';
      template = (dict as Record<string, string>)[`${key}_${form}`];
    }
    template ??= (dict as Record<string, string>)[key] ?? (en as Record<string, string>)[key] ?? key;
    if (!params) return template;
    return template.replace(/\{(\w+)\}/g, (_, name: string) =>
      name in params ? String(params[name]) : `{${name}}`,
    );
  };
}

export const i18n = new I18nStore();
export const t = i18n.t;
export type { MessageKey };
