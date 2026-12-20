import { TranslocoTestingModule, TranslocoTestingOptions } from '@jsverse/transloco';
import es from '../../public/i18n/es.json';
import sv from '../../public/i18n/sv.json';

/** Transloco for unit tests, with the real translation files and no HTTP. */
export function translocoTesting(options: TranslocoTestingOptions = {}) {
  return TranslocoTestingModule.forRoot({
    langs: { sv, es },
    // Same switching behaviour as the real app (see app.config.ts).
    translocoConfig: {
      availableLangs: ['sv', 'es'],
      defaultLang: 'sv',
      reRenderOnLangChange: true,
    },
    preloadLangs: true,
    ...options,
  });
}
