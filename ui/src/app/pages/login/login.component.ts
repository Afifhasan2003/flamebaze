import { Component, inject, signal, OnInit } from '@angular/core';
import { CommonModule } from '@angular/common';
import { FormsModule } from '@angular/forms';
import { HttpClient } from '@angular/common/http';
import { Router } from '@angular/router';
import { ConfigService } from '../../config.service';
import { LucideAngularModule, Flame } from 'lucide-angular';

@Component({
  selector: 'app-login',
  standalone: true,
  imports: [CommonModule, FormsModule, LucideAngularModule],
  template: `
    <div class="flex items-center justify-center min-h-screen w-full p-4">
      <div class="bg-slate-800 p-10 rounded-xl border border-slate-700 w-full max-w-md">
        <div class="text-center mb-8">
          <div class="flex justify-center mb-3">
            <lucide-icon [img]="Flame" class="text-orange-400" [size]="40" aria-hidden="true"></lucide-icon>
          </div>
          <h1 class="text-2xl font-semibold text-slate-50 mb-1">Flamebaze Console</h1>
          <p class="text-slate-400 text-sm">Sign in to manage your backend services</p>
        </div>

        <form (ngSubmit)="onSubmit()">
          @if (errorMessage()) {
            <div class="bg-red-950 text-red-200 px-3.5 py-2.5 rounded-md text-sm mb-5 border border-red-900">
              {{ errorMessage() }}
            </div>
          }

          <div class="mb-5">
            <label for="username" class="block text-slate-300 text-sm font-medium mb-1.5">Username</label>
            <input
              type="text"
              id="username"
              name="username"
              [(ngModel)]="username"
              required
              autocomplete="username"
              placeholder="admin"
              class="w-full px-3.5 py-2.5 bg-slate-900 border border-slate-700 rounded-md text-slate-50 text-sm outline-none focus:border-sky-400"
            />
          </div>

          <div class="mb-5">
            <label for="password" class="block text-slate-300 text-sm font-medium mb-1.5">Password</label>
            <input
              type="password"
              id="password"
              name="password"
              [(ngModel)]="password"
              required
              autocomplete="current-password"
              placeholder="••••••••••••"
              class="w-full px-3.5 py-2.5 bg-slate-900 border border-slate-700 rounded-md text-slate-50 text-sm outline-none focus:border-sky-400"
            />
          </div>

          <button
            type="submit"
            [disabled]="loading()"
            class="w-full py-3 bg-sky-400 hover:bg-sky-300 disabled:opacity-60 disabled:cursor-not-allowed text-slate-900 rounded-md font-semibold text-sm mt-2 transition-colors"
          >
            {{ loading() ? 'Signing in...' : 'Sign In' }}
          </button>
        </form>
      </div>
    </div>
  `,
})
export class LoginComponent implements OnInit {
  private http = inject(HttpClient);
  private configService = inject(ConfigService);
  private router = inject(Router);

  readonly Flame = Flame;

  username = '';
  password = '';
  loading = signal(false);
  errorMessage = signal('');

  ngOnInit() {
    this.configService.loadConfig().subscribe({
      next: (cfg) => {
        if (!cfg.has_admin) {
          this.router.navigate(['/no-admin']);
        }
      },
    });
  }

  onSubmit() {
    if (!this.username || !this.password) {
      this.errorMessage.set('Username and password are required');
      return;
    }

    this.loading.set(true);
    this.errorMessage.set('');

    this.http.post('/_admin/login', { username: this.username, password: this.password }).subscribe({
      next: () => {
        this.loading.set(false);
        this.router.navigate(['/']);
      },
      error: (err) => {
        this.loading.set(false);
        this.errorMessage.set(err.error?.error || 'Authentication failed');
      },
    });
  }
}
