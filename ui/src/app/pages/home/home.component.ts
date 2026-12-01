import { Component, inject, OnInit, signal } from '@angular/core';
import { CommonModule } from '@angular/common';
import { FormsModule } from '@angular/forms';
import { HttpClient } from '@angular/common/http';
import { Router, RouterLink } from '@angular/router';
import { LucideAngularModule, Flame, LayoutGrid, Plus, LogOut } from 'lucide-angular';

interface AdminUser {
  id: string;
  username: string;
  role: string;
}

interface AppRecord {
  id: string;
  name: string;
  project_id: string;
  api_key: string;
  created_at: string;
}

@Component({
  selector: 'app-home',
  standalone: true,
  imports: [CommonModule, FormsModule, RouterLink, LucideAngularModule],
  template: `
    <div class="flex min-h-screen w-full bg-slate-900 text-slate-50">
      <!-- Sidebar -->
      <aside class="w-60 shrink-0 bg-slate-950 border-r border-slate-800 flex flex-col">
        <div class="px-5 py-4 border-b border-slate-800 flex items-center gap-2 font-bold text-lg text-slate-50">
          <lucide-icon [img]="Flame" class="text-orange-400" [size]="22" aria-hidden="true"></lucide-icon>
          <span>Flamebaze</span>
        </div>
        <nav class="flex-1 p-3 space-y-1">
          <a
            routerLink="/"
            class="flex items-center gap-2.5 px-3 py-2 rounded-lg text-sm bg-sky-500/15 text-sky-400 font-medium"
          >
            <lucide-icon [img]="LayoutGrid" [size]="16" aria-hidden="true"></lucide-icon>
            <span>Apps</span>
          </a>
        </nav>
        <div class="p-4 border-t border-slate-800">
          @if (currentUser(); as user) {
            <div class="text-xs text-slate-400 mb-2 truncate">
              Signed in as <span class="text-slate-200 font-medium">{{ user.username }}</span>
            </div>
          }
          <button
            (click)="logout()"
            class="w-full bg-slate-800 hover:bg-slate-700 text-slate-200 border border-slate-700 px-3 py-1.5 rounded-md text-xs font-medium transition-colors flex items-center justify-center gap-1.5"
          >
            <lucide-icon [img]="LogOut" [size]="12" aria-hidden="true"></lucide-icon>
            Logout
          </button>
        </div>
      </aside>

      <!-- Main Content -->
      <div class="flex-1 flex flex-col min-w-0">
        <header class="h-14 px-8 bg-slate-900 border-b border-slate-800 flex items-center justify-between">
          <h1 class="text-base font-semibold text-slate-100">Your Flamebaze Apps</h1>
          <button
            (click)="openCreateModal()"
            class="bg-sky-400 hover:bg-sky-300 text-slate-950 font-semibold text-xs px-3.5 py-2 rounded-md transition-colors flex items-center gap-1.5"
          >
            <lucide-icon [img]="Plus" [size]="14" aria-hidden="true"></lucide-icon>
            Create App
          </button>
        </header>

        <main class="flex-1 p-8 max-w-6xl w-full">
          @if (loadingApps()) {
            <div class="text-sm text-slate-400">Loading apps...</div>
          } @else {
            <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-5">
              <!-- Create App Card -->
              <button
                (click)="openCreateModal()"
                class="flex flex-col items-center justify-center min-h-[168px] rounded-xl border-2 border-dashed border-slate-700 hover:border-sky-400 bg-slate-900/50 hover:bg-slate-800/50 p-6 text-center transition-colors group"
              >
                <div class="w-10 h-10 rounded-full bg-sky-400/10 text-sky-400 flex items-center justify-center mb-3 group-hover:bg-sky-400/20">
                  <lucide-icon [img]="Plus" [size]="22" aria-hidden="true"></lucide-icon>
                </div>
                <div class="font-semibold text-slate-100 text-sm">Create App</div>
                <div class="text-xs text-slate-400 mt-1">Add a new Flamebaze project</div>
              </button>

              <!-- Existing App Cards -->
              @for (app of apps(); track app.id) {
                <a
                  [routerLink]="['/apps', app.project_id, 'overview']"
                  class="flex flex-col justify-between min-h-[168px] bg-slate-800 hover:border-sky-400/70 border border-slate-700 rounded-xl p-6 transition-colors"
                >
                  <div>
                    <div class="flex items-center justify-between gap-2 mb-2">
                      <span class="text-lg font-semibold text-slate-50 truncate">{{ app.name }}</span>
                      <span class="text-[11px] px-2 py-0.5 rounded-full bg-slate-700 text-slate-300 shrink-0">Active</span>
                    </div>
                    <div class="text-xs font-mono text-sky-400 truncate">{{ app.project_id }}</div>
                  </div>
                  <div class="text-xs text-slate-400 pt-4 border-t border-slate-700/70 flex items-center justify-between">
                    <span>Open console</span>
                    <span>→</span>
                  </div>
                </a>
              }
            </div>
          }
        </main>
      </div>

      <!-- Create App Modal -->
      @if (showCreateModal()) {
        <div class="fixed inset-0 z-50 flex items-center justify-center bg-black/60 p-4">
          <div class="bg-slate-800 border border-slate-700 rounded-xl w-full max-w-md p-6">
            <h2 class="text-lg font-semibold text-slate-50 mb-1">Create a new app</h2>
            <p class="text-xs text-slate-400 mb-5">Generate API credentials and SDK config for your app.</p>

            <form (ngSubmit)="createApp()">
              @if (createError()) {
                <div class="bg-red-950 border border-red-900 text-red-200 text-xs px-3 py-2 rounded-md mb-4">
                  {{ createError() }}
                </div>
              }

              <div class="mb-4">
                <label class="block text-xs font-medium text-slate-300 mb-1.5">App Name</label>
                <input
                  type="text"
                  name="appName"
                  [(ngModel)]="newAppName"
                  required
                  placeholder="My Awesome App"
                  class="w-full px-3 py-2 bg-slate-900 border border-slate-700 rounded-md text-sm text-slate-50 outline-none focus:border-sky-400"
                />
              </div>

              <div class="mb-6">
                <label class="block text-xs font-medium text-slate-300 mb-1.5">Project ID (optional)</label>
                <input
                  type="text"
                  name="projectId"
                  [(ngModel)]="newProjectId"
                  placeholder="my-awesome-app"
                  class="w-full px-3 py-2 bg-slate-900 border border-slate-700 rounded-md text-sm font-mono text-slate-50 outline-none focus:border-sky-400"
                />
              </div>

              <div class="flex justify-end gap-2">
                <button
                  type="button"
                  (click)="showCreateModal.set(false)"
                  class="px-4 py-2 rounded-md text-xs font-medium bg-slate-700 hover:bg-slate-600 text-slate-200"
                >
                  Cancel
                </button>
                <button
                  type="submit"
                  [disabled]="creating()"
                  class="px-4 py-2 rounded-md text-xs font-semibold bg-sky-400 hover:bg-sky-300 disabled:opacity-60 text-slate-950"
                >
                  {{ creating() ? 'Creating...' : 'Create App' }}
                </button>
              </div>
            </form>
          </div>
        </div>
      }
    </div>
  `,
})
export class HomeComponent implements OnInit {
  private http = inject(HttpClient);
  private router = inject(Router);

  readonly Flame = Flame;
  readonly LayoutGrid = LayoutGrid;
  readonly Plus = Plus;
  readonly LogOut = LogOut;

  currentUser = signal<AdminUser | null>(null);
  apps = signal<AppRecord[]>([]);
  loadingApps = signal(true);

  showCreateModal = signal(false);
  newAppName = '';
  newProjectId = '';
  creating = signal(false);
  createError = signal('');

  ngOnInit() {
    this.http.get<AdminUser>('/_admin/me').subscribe({
      next: (user) => {
        this.currentUser.set(user);
        this.loadApps();
      },
      error: () => this.router.navigate(['/login']),
    });
  }

  loadApps() {
    this.loadingApps.set(true);
    this.http.get<{ apps: AppRecord[] }>('/_admin/apps').subscribe({
      next: (res) => {
        this.apps.set(res.apps);
        this.loadingApps.set(false);
      },
      error: () => this.loadingApps.set(false),
    });
  }

  openCreateModal() {
    this.newAppName = '';
    this.newProjectId = '';
    this.createError.set('');
    this.showCreateModal.set(true);
  }

  createApp() {
    if (!this.newAppName.trim()) {
      this.createError.set('App name is required');
      return;
    }
    this.creating.set(true);
    this.createError.set('');

    this.http
      .post<AppRecord>('/_admin/apps', {
        name: this.newAppName.trim(),
        project_id: this.newProjectId.trim() || null,
      })
      .subscribe({
        next: (app) => {
          this.creating.set(false);
          this.showCreateModal.set(false);
          this.router.navigate(['/apps', app.project_id, 'overview']);
        },
        error: (err) => {
          this.creating.set(false);
          this.createError.set(err.error?.error || 'Failed to create app');
        },
      });
  }

  logout() {
    this.http.post('/_admin/logout', {}).subscribe({
      next: () => this.router.navigate(['/login']),
      error: () => this.router.navigate(['/login']),
    });
  }
}
