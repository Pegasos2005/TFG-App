import { Component, inject } from '@angular/core';
import { TranslocoDirective } from '@jsverse/transloco';
import { LanguageService } from '../core/i18n/language.service';
import { LANGUAGES, LanguageCode } from '../core/i18n/languages';

@Component({
  selector: 'app-language-select',
  imports: [TranslocoDirective],
  templateUrl: './language-select.html',
})
export class LanguageSelect {
  protected readonly languageService = inject(LanguageService);
  protected readonly languages = LANGUAGES;

  protected onChange(event: Event): void {
    this.languageService.change((event.target as HTMLSelectElement).value as LanguageCode);
  }
}
