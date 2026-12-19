import { writable, derived } from 'svelte/store';
import { en, type Messages } from './en';
import { es } from './es';

export type Lang = 'es' | 'en';

const catalogs: Record<Lang, Messages> = { es, en };

function detect(): Lang {
  if (typeof window === 'undefined') return 'es';
  // An explicit ?lang= in a shared link wins over the saved preference.
  const param = new URLSearchParams(window.location.search).get('lang');
  if (param === 'es' || param === 'en') return param;
  const saved = window.localStorage.getItem('sinter-kit-lang');
  if (saved === 'es' || saved === 'en') return saved;
  const nav = window.navigator.language?.toLowerCase() ?? '';
  if (nav.startsWith('en')) return 'en';
  return 'es'; // Spanish by default, including any other browser language.
}

export const lang = writable<Lang>(detect());
export const t = derived(lang, ($lang) => catalogs[$lang]);

export function setLang(next: Lang) {
  lang.set(next);
  if (typeof window !== 'undefined') {
    window.localStorage.setItem('sinter-kit-lang', next);
    document.documentElement.lang = next;
  }
}

lang.subscribe(($lang) => {
  if (typeof document === 'undefined') return;
  document.documentElement.lang = $lang;
  document.title = catalogs[$lang].metaTitle;
  document
    .querySelector('meta[name="description"]')
    ?.setAttribute('content', catalogs[$lang].metaDescription);
});
