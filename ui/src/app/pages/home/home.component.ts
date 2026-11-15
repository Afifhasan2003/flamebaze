import { Component, inject, OnInit, signal } from '@angular/core';
import { CommonModule } from '@angular/common';
import { HttpClient } from '@angular/common/http';
import { Router } from '@angular/router';

interface AdminUser {
  id: string;
  username: string;
  role: string;
}

@Component({
  selector: 'app-home',
  standalone: true,
  imports: [CommonModule],
  template: `
    <div class="layout">
      <header class="topbar">
        <div class="brand">
          <span class="logo">🔥</span>
          <span class="title">Flamebase</span>
        </div>
        <div class="user-info">
          @if (currentUser(); as user) {
            <span class="username">{{ user.username }} ({{ user.role }})</span>
          }
          <button (click)="logout()" class="btn-logout">Logout</button>
        </div>
      </header>

      <main class="content">
        <div class="welcome-card">
          <h2>Dashboard</h2>
          <p>Welcome to Flamebase Console. All services are running and ready.</p>
        </div>
      </main>
    </div>
  `,
  styles: [`
    .layout {
      display: flex;
      flex-direction: column;
      width: 100vw;
      min-height: 100vh;
    }
    .topbar {
      display: flex;
      align-items: center;
      justify-content: space-between;
      padding: 1rem 2rem;
      background-color: #1e293b;
      border-bottom: 1px solid #334155;
    }
    .brand {
      display: flex;
      align-items: center;
      gap: 0.5rem;
      font-weight: 700;
      font-size: 1.15rem;
      color: #f8fafc;
    }
    .logo {
      font-size: 1.4rem;
    }
    .user-info {
      display: flex;
      align-items: center;
      gap: 1rem;
    }
    .username {
      font-size: 0.9rem;
      color: #cbd5e1;
    }
    .btn-logout {
      background-color: #334155;
      color: #f8fafc;
      border: 1px solid #475569;
      padding: 0.4rem 0.85rem;
      border-radius: 6px;
      font-size: 0.85rem;
    }
    .btn-logout:hover {
      background-color: #475569;
    }
    .content {
      padding: 2rem;
      max-width: 1200px;
      margin: 0 auto;
      width: 100%;
    }
    .welcome-card {
      background-color: #1e293b;
      border: 1px solid #334155;
      border-radius: 8px;
      padding: 1.75rem;
    }
    .welcome-card h2 {
      font-size: 1.25rem;
      margin-bottom: 0.5rem;
      color: #f8fafc;
    }
    .welcome-card p {
      color: #94a3b8;
      font-size: 0.95rem;
    }
  `]
})
export class HomeComponent implements OnInit {
  private http = inject(HttpClient);
  private router = inject(Router);

  currentUser = signal<AdminUser | null>(null);

  ngOnInit() {
    this.http.get<AdminUser>('/_admin/me').subscribe({
      next: (user) => this.currentUser.set(user),
      error: () => this.router.navigate(['/login']),
    });
  }

  logout() {
    this.http.post('/_admin/logout', {}).subscribe({
      next: () => this.router.navigate(['/login']),
      error: () => this.router.navigate(['/login']),
    });
  }
}
