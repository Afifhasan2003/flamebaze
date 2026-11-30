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
    <div class="flex flex-col w-full min-h-screen">
      <header class="flex items-center justify-between px-8 py-4 bg-slate-800 border-b border-slate-700">
        <div class="flex items-center gap-2 font-bold text-lg text-slate-50">
          <span class="text-2xl">🔥</span>
          <span>Flamebase</span>
        </div>
        <div class="flex items-center gap-4">
          @if (currentUser(); as user) {
            <span class="text-sm text-slate-300">{{ user.username }} ({{ user.role }})</span>
          }
          <button
            (click)="logout()"
            class="bg-slate-700 hover:bg-slate-600 text-slate-50 border border-slate-600 px-3.5 py-1.5 rounded-md text-sm transition-colors"
          >
            Logout
          </button>
        </div>
      </header>

      <main class="p-8 max-w-6xl mx-auto w-full">
        <div class="bg-slate-800 border border-slate-700 rounded-lg p-7">
          <h2 class="text-xl font-semibold mb-2 text-slate-50">Dashboard</h2>
          <p class="text-slate-400 text-sm">Welcome to Flamebase Console. All services are running and ready.</p>
        </div>
      </main>
    </div>
  `,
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
