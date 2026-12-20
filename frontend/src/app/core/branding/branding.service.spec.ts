import { provideHttpClient } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { TestBed } from '@angular/core/testing';
import { BrandingService, DEFAULT_BRANDING } from './branding.service';

describe('BrandingService', () => {
  let service: BrandingService;
  let http: HttpTestingController;

  beforeEach(() => {
    TestBed.configureTestingModule({
      providers: [provideHttpClient(), provideHttpClientTesting()],
    });
    service = TestBed.inject(BrandingService);
    http = TestBed.inject(HttpTestingController);
    vi.spyOn(console, 'warn').mockImplementation(() => undefined);
  });

  afterEach(() => http.verify());

  /** Starts `load()`, answers the config request with `respond` and waits for it. */
  async function loadWith(respond: (request: ReturnType<typeof http.expectOne>) => void) {
    const loading = service.load();
    respond(http.expectOne('/branding/config.json'));
    await loading;
  }

  const brandStyle = (name: string) => document.documentElement.style.getPropertyValue(name);

  it('applies the loaded brand', async () => {
    await loadWith((r) =>
      r.flush({
        name: 'Acme Rehab',
        logoUrl: '/branding/acme.svg',
        colors: { primary: '#ffffff', onPrimary: '#000000', accent: '#ff0000' },
      }),
    );

    expect(service.branding().name).toBe('Acme Rehab');
    expect(document.title).toBe('Acme Rehab');
    expect(brandStyle('--brand-accent')).toBe('#ff0000');
  });

  it('fills missing fields with the defaults', async () => {
    await loadWith((r) => r.flush({ name: 'Acme Rehab', colors: { accent: '#ff0000' } }));

    expect(service.branding().logoUrl).toBe(DEFAULT_BRANDING.logoUrl);
    expect(service.branding().colors.primary).toBe(DEFAULT_BRANDING.colors.primary);
    expect(service.branding().colors.accent).toBe('#ff0000');
  });

  it('keeps the defaults when the config cannot be loaded', async () => {
    await loadWith((r) => r.flush('missing', { status: 404, statusText: 'Not Found' }));

    expect(service.branding()).toEqual(DEFAULT_BRANDING);
    expect(document.title).toBe(DEFAULT_BRANDING.name);
    expect(brandStyle('--brand-primary')).toBe(DEFAULT_BRANDING.colors.primary);
  });
});
