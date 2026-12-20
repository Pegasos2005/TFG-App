import { TestBed } from '@angular/core/testing';
import { TranslocoService } from '@jsverse/transloco';
import { translocoTesting } from '../../testing/transloco-testing';
import { LanguageSelect } from './language-select';

describe('LanguageSelect', () => {
  beforeEach(() => {
    localStorage.clear();
    TestBed.configureTestingModule({ imports: [LanguageSelect, translocoTesting()] });
  });

  it('lists both languages with an accessible label', async () => {
    const fixture = TestBed.createComponent(LanguageSelect);
    await fixture.whenStable();
    const select = (fixture.nativeElement as HTMLElement).querySelector('select')!;

    expect(Array.from(select.options).map((option) => option.value)).toEqual(['sv', 'es']);
    expect(select.getAttribute('aria-label')).toBe('Språk');
  });

  it('switches the language when another option is chosen', async () => {
    const fixture = TestBed.createComponent(LanguageSelect);
    await fixture.whenStable();
    const select = (fixture.nativeElement as HTMLElement).querySelector('select')!;

    select.value = 'es';
    select.dispatchEvent(new Event('change'));
    await fixture.whenStable();

    expect(TestBed.inject(TranslocoService).getActiveLang()).toBe('es');
    expect(select.getAttribute('aria-label')).toBe('Idioma');
  });
});
