import { provideHttpClient } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { TestBed } from '@angular/core/testing';
import { translocoTesting } from '../../testing/transloco-testing';
import { ApiStatus } from './api-status';

describe('ApiStatus', () => {
  let http: HttpTestingController;

  beforeEach(() => {
    TestBed.configureTestingModule({
      imports: [ApiStatus, translocoTesting()],
      providers: [provideHttpClient(), provideHttpClientTesting()],
    });
    http = TestBed.inject(HttpTestingController);
  });

  afterEach(() => http.verify());

  /** Renders the badge, answers the health request with `respond` and returns the badge. */
  async function badgeAfter(respond: (request: ReturnType<typeof http.expectOne>) => void) {
    const fixture = TestBed.createComponent(ApiStatus);
    fixture.detectChanges();
    respond(http.expectOne('/api/health'));
    await fixture.whenStable();
    return (fixture.nativeElement as HTMLElement).querySelector('.api-status')!;
  }

  async function stateAfter(respond: (request: ReturnType<typeof http.expectOne>) => void) {
    return (await badgeAfter(respond)).className;
  }

  it('shows ok when the backend answers', async () => {
    const badge = await badgeAfter((r) => r.flush({ status: 'ok', database: 'ok' }));
    expect(badge.className).toContain('ok');
    expect(badge.textContent).toContain('API: ansluten');
  });

  it('shows degraded on 503 (database down)', async () => {
    const classes = await stateAfter((r) =>
      r.flush(
        { status: 'degraded', database: 'unavailable' },
        { status: 503, statusText: 'Service Unavailable' },
      ),
    );
    expect(classes).toContain('degraded');
  });

  it('shows offline when the backend does not answer', async () => {
    const classes = await stateAfter((r) => r.error(new ProgressEvent('error')));
    expect(classes).toContain('offline');
  });
});
