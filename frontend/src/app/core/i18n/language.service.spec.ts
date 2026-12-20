import { TestBed } from '@angular/core/testing';
import { TranslocoService, TranslocoTestingModule } from '@jsverse/transloco';
import { LanguageService } from './language.service';

describe('LanguageService', () => {
  let service: LanguageService;
  let transloco: TranslocoService;

  beforeEach(() => {
    localStorage.clear();
    TestBed.configureTestingModule({
      imports: [
        TranslocoTestingModule.forRoot({
          langs: { sv: {}, es: {} },
          translocoConfig: { availableLangs: ['sv', 'es'], defaultLang: 'sv' },
        }),
      ],
    });
    service = TestBed.inject(LanguageService);
    transloco = TestBed.inject(TranslocoService);
  });

  it('starts in Swedish when nothing is saved', () => {
    service.init();
    expect(transloco.getActiveLang()).toBe('sv');
    expect(document.documentElement.lang).toBe('sv');
  });

  it('remembers the chosen language', () => {
    service.change('es');
    expect(localStorage.getItem('language')).toBe('es');

    service.init();
    expect(service.current()).toBe('es');
  });

  it('ignores an unknown saved value', () => {
    localStorage.setItem('language', 'xx');
    service.init();
    expect(service.current()).toBe('sv');
  });
});
