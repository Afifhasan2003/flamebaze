import { Component, inject, signal, OnInit } from '@angular/core';
import { CommonModule } from '@angular/common';
import { FormsModule } from '@angular/forms';
import { HttpClient } from '@angular/common/http';
import { Router } from '@angular/router';
import { ConfigService } from '../../config.service';

@Component({
  selector: 'app-login',
  standalone: true,
  imports: [CommonModule, FormsModule],
  template: `
    <div class="login-wrapper">
      <div class="login-card">
        <div class="header">
          <div class="logo">🔥</div>
          <h1>Flamebase Console</h1>
          <p>Sign in to manage your backend services</p>
        </div>

        <form (ngSubmit)="onSubmit()">
          @if (errorMessage()) {
            <div class="error-banner">{{ errorMessage() }}</div>
          }

          <div class="form-group">
            <label for="username">Username</label>
            <input
              type="text"
              id="username"
              name="username"
              [(ngModel)]="username"
              required
              autocomplete="username"
              placeholder="admin"
            />
          </div>

          <div class="form-group">
            <label for="password">Password</label>
            <input
              type="password"
              id="password"
              name="password"
              [(ngModel)]="password"
              required
              autocomplete="current-password"
              placeholder="••••••••••••"
            />
          </div>

          <button type="submit" [disabled]="loading()" class="btn-submit">
            {{ loading() ? 'Signing in...' : 'Sign In' }}
          </button>
        </form>
      </div>
    </div>
  `,
  styles: [`
    .login-wrapper {
      display: flex;
      align-items: center;
      justify-content: center;
      min-height: 100vh;
      width: 100vw;
      padding: 1rem;
    }
    .login-card {
      background-color: #1e293b;
      padding: 2.5rem;
      border-radius: 12px;
      border: 1px solid #334155;
      width: 100%;
      max-width: 400px;
    }
    .header {
      text-align: center;
      margin-bottom: 2rem;
    }
    .logo {
      font-size: 2.5rem;
      margin-bottom: 0.5rem;
    }
    h1 {
      font-size: 1.5rem;
      color: #f8fafc;
      margin-bottom: 0.25rem;
    }
    p {
      color: #94a3b8;
      font-size: 0.875rem;
    }
    .form-group {
      margin-bottom: 1.25rem;
    }
    label {
      display: block;
      color: #cbd5e1;
      font-size: 0.875rem;
      font-weight: 500;
      margin-bottom: 0.35rem;
    }
    input {
      width: 100%;
      padding: 0.65rem 0.85rem;
      background-color: #0f172a;
      border: 1px solid #334155;
      border-radius: 6px;
      color: #f8fafc;
      font-size: 0.95rem;
      outline: none;
    }
    input:focus {
      border-color: #38bdf8;
    }
    .error-banner {
      background-color: #7f1d1d;
      color: #fecaca;
      padding: 0.65rem 0.85rem;
      border-radius: 6px;
      font-size: 0.85rem;
      margin-bottom: 1.25rem;
    }
    .btn-submit {
      width: 100%;
      padding: 0.75rem;
      background-color: #38bdf8;
      color: #0f172a;
      border: none;
      border-radius: 6px;
      font-weight: 600;
      font-size: 0.95rem;
      margin-top: 0.5rem;
    }
    .btn-submit:hover:not(:disabled) {
      background-color: #7dd3fc;
    }
    .btn-submit:disabled {
      opacity: 0.6;
      cursor: not-allowed;
    }
  `]
})
export class LoginComponent implements OnInit {
  private http = inject(HttpClient);
  private configService = inject(ConfigService);
  private router = inject(Router);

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
