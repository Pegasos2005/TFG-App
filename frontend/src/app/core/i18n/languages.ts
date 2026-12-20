/** Interface languages. Names are written in their own language, so they never get translated. */
export const LANGUAGES = [
  { code: 'sv', name: 'Svenska' },
  { code: 'es', name: 'Español' },
] as const;

export type LanguageCode = (typeof LANGUAGES)[number]['code'];

/** Most users are Swedish patients. */
export const DEFAULT_LANGUAGE: LanguageCode = 'sv';

export const AVAILABLE_LANGUAGES: LanguageCode[] = LANGUAGES.map((language) => language.code);
