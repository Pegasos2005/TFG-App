import { HttpClient } from '@angular/common/http';
import { DOCUMENT, Injectable, inject, signal } from '@angular/core';
import { firstValueFrom } from 'rxjs';

/**
 * White-label settings. The public repo ships a generic brand in
 * `public/branding/`; each deployment mounts its own folder on top of it.
 */
export interface Branding {
  name: string;
  logoUrl: string;
  colors: {
    /** Header and highlighted surfaces. */
    primary: string;
    /** Text on top of `primary`. */
    onPrimary: string;
    /** Buttons and links. */
    accent: string;
  };
}

export const DEFAULT_BRANDING: Branding = {
  name: 'Rehab',
  logoUrl: '/branding/logo.svg',
  colors: { primary: '#e0f2fe', onPrimary: '#0c4a6e', accent: '#0284c7' },
};

@Injectable({ providedIn: 'root' })
export class BrandingService {
  private readonly http = inject(HttpClient);
  private readonly document = inject(DOCUMENT);

  readonly branding = signal<Branding>(DEFAULT_BRANDING);

  /** Loads `/branding/config.json`. If it is missing or broken, the defaults stay. */
  async load(): Promise<void> {
    try {
      const config = await firstValueFrom(
        this.http.get<Partial<Branding>>('/branding/config.json'),
      );
      this.branding.set({
        ...DEFAULT_BRANDING,
        ...config,
        colors: { ...DEFAULT_BRANDING.colors, ...config.colors },
      });
    } catch (error) {
      console.warn('Branding config not loaded, using defaults', error);
    }
    this.apply(this.branding());
  }

  private apply(branding: Branding): void {
    this.document.title = branding.name;
    // CSS variables, so any stylesheet can use var(--brand-primary) and friends.
    const style = this.document.documentElement.style;
    style.setProperty('--brand-primary', branding.colors.primary);
    style.setProperty('--brand-on-primary', branding.colors.onPrimary);
    style.setProperty('--brand-accent', branding.colors.accent);
  }
}
