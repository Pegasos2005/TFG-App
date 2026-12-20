import { Component, inject } from '@angular/core';
import { RouterOutlet } from '@angular/router';
import { BrandingService } from './core/branding/branding.service';
import { ApiStatus } from './layout/api-status';
import { LanguageSelect } from './layout/language-select';

@Component({
  imports: [RouterOutlet, ApiStatus, LanguageSelect],
  selector: 'app-root',
  styleUrl: './app.scss',
  templateUrl: './app.html',
})
export class App {
  protected readonly branding = inject(BrandingService).branding;
}
