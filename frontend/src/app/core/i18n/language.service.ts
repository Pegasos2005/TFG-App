import { DOCUMENT, Injectable, inject } from '@angular/core';
import { TranslocoService } from '@jsverse/transloco';
import { AVAILABLE_LANGUAGES, DEFAULT_LANGUAGE, LanguageCode } from './languages';

const STORAGE_KEY = 'language';

/** Active interface language: remembered in the browser, Swedish by default. */
@Injectable({ providedIn: 'root' })
export class LanguageService {
  private readonly transloco = inject(TranslocoService);
  private readonly document = inject(DOCUMENT);

  /** Applies the saved language (or the default). Called once at startup. */
  init(): void {
    this.apply(this.saved() ?? DEFAULT_LANGUAGE);
  }

  current(): LanguageCode {
    return this.transloco.getActiveLang() as LanguageCode;
  }

  change(language: LanguageCode): void {
    localStorage.setItem(STORAGE_KEY, language);
    this.apply(language);
  }

  private apply(language: LanguageCode): void {
    this.transloco.setActiveLang(language);
    // Screen readers and the browser use <html lang> to pick pronunciation and spelling.
    this.document.documentElement.lang = language;
  }

  private saved(): LanguageCode | null {
    const value = localStorage.getItem(STORAGE_KEY);
    return AVAILABLE_LANGUAGES.includes(value as LanguageCode) ? (value as LanguageCode) : null;
  }
}
