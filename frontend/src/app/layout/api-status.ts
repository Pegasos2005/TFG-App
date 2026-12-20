import { HttpErrorResponse } from '@angular/common/http';
import { Component, OnInit, inject, signal } from '@angular/core';
import { TranslocoDirective } from '@jsverse/transloco';
import { HealthService } from '../core/api/health.service';

export type ApiState = 'checking' | 'ok' | 'degraded' | 'offline';

/** Small badge that shows whether the backend (and its database) answers. */
@Component({
  selector: 'app-api-status',
  imports: [TranslocoDirective],
  templateUrl: './api-status.html',
  styleUrl: './api-status.scss',
})
export class ApiStatus implements OnInit {
  private readonly health = inject(HealthService);

  // Signals: when `state` changes, Angular updates the template (no zone.js needed).
  protected readonly state = signal<ApiState>('checking');

  ngOnInit(): void {
    this.health.check().subscribe({
      next: () => this.state.set('ok'),
      // 503 means the backend answers but the database does not.
      error: (error: HttpErrorResponse) =>
        this.state.set(error.status === 503 ? 'degraded' : 'offline'),
    });
  }
}
