import { Component, inject, OnInit, signal } from '@angular/core';
import { CommonModule } from '@angular/common';
import { HttpClient } from '@angular/common/http';
import { ActivatedRoute, Router, RouterLink } from '@angular/router';
import {
  LucideAngularModule,
  Flame, Home, ShieldCheck, Database, HardDrive, Zap, Settings, Download,
} from 'lucide-angular';
import { AuthPanelComponent } from './auth-panel.component';

interface AppRecord {
  id: string;
  name: string;
  project_id: string;
  api_key: string;
  created_at: string;
}

interface AppSecrets {
  apiKey: string;
  authDomain: string;
  projectId: string;
  storageBucket: string;
  appId: string;
  flamebaze: {
    appName: string;
    consoleUrl: string;
    authUrl: string;
    flamestoreUrl: string;
    storageUrl: string;
    functionsUrl: string;
  };
}

type SectionKey = 'overview' | 'auth' | 'flamestore' | 'storage' | 'functions' | 'settings';

@Component({
  selector: 'app-workspace',
  standalone: true,
  imports: [CommonModule, RouterLink, LucideAngularModule, AuthPanelComponent],
  template: `
    <div class="flex min-h-screen w-full bg-slate-900 text-slate-50">
      <!-- Firebase-like Left Sidebar -->
      <aside class="w-64 shrink-0 bg-slate-950 border-r border-slate-800 flex flex-col">
        <div class="px-5 py-4 border-b border-slate-800 flex items-center justify-between">
          <a routerLink="/" class="flex items-center gap-2 text-slate-200 hover:text-white font-semibold text-sm">
            <lucide-icon [img]="Flame" class="text-orange-400" [size]="18" aria-hidden="true"></lucide-icon>
            <span>Flamebaze</span>
          </a>
          <a routerLink="/" class="text-xs text-slate-400 hover:text-sky-400">All Apps</a>
        </div>

        @if (app(); as currentApp) {
          <div class="px-5 py-4 border-b border-slate-800">
            <div class="text-sm font-semibold text-slate-100 truncate">{{ currentApp.name }}</div>
            <div class="text-xs font-mono text-slate-400 truncate mt-0.5">{{ currentApp.project_id }}</div>
          </div>
        }

        <nav class="flex-1 p-3 space-y-1">
          <button
            (click)="selectSection('overview')"
            [class]="navClass('overview')"
          >
            <lucide-icon [img]="Home" [size]="16" aria-hidden="true"></lucide-icon>
            <span>Project Overview</span>
          </button>

          <div class="pt-4 pb-1 px-3 text-[11px] font-semibold uppercase tracking-wider text-slate-500">
            Build
          </div>

          <button (click)="selectSection('auth')" [class]="navClass('auth')">
            <lucide-icon [img]="ShieldCheck" [size]="16" aria-hidden="true"></lucide-icon>
            <span>Authentication</span>
          </button>
          <button (click)="selectSection('flamestore')" [class]="navClass('flamestore')">
            <lucide-icon [img]="Database" [size]="16" aria-hidden="true"></lucide-icon>
            <span>Flamestore</span>
          </button>
          <button (click)="selectSection('storage')" [class]="navClass('storage')">
            <lucide-icon [img]="HardDrive" [size]="16" aria-hidden="true"></lucide-icon>
            <span>Storage</span>
          </button>
          <button (click)="selectSection('functions')" [class]="navClass('functions')">
            <lucide-icon [img]="Zap" [size]="16" aria-hidden="true"></lucide-icon>
            <span>Functions</span>
          </button>

          <div class="pt-4 pb-1 px-3 text-[11px] font-semibold uppercase tracking-wider text-slate-500">
            Configure
          </div>

          <button (click)="selectSection('settings')" [class]="navClass('settings')">
            <lucide-icon [img]="Settings" [size]="16" aria-hidden="true"></lucide-icon>
            <span>Project Settings</span>
          </button>
        </nav>
      </aside>

      <!-- Main Workspace -->
      <div class="flex-1 flex flex-col min-w-0">
        <header class="h-14 px-8 bg-slate-900 border-b border-slate-800 flex items-center justify-between">
          <h1 class="text-base font-semibold text-slate-100 capitalize">
            {{ sectionTitle() }}
          </h1>
          @if (app(); as currentApp) {
            <button
              (click)="downloadSecrets()"
              class="bg-sky-400 hover:bg-sky-300 text-slate-950 font-semibold text-xs px-3.5 py-2 rounded-md transition-colors flex items-center gap-1.5"
            >
              <lucide-icon [img]="Download" [size]="13" aria-hidden="true"></lucide-icon>
              Download Secrets JSON
            </button>
          }
        </header>

        <main class="flex-1 p-8 max-w-5xl w-full">
          @if (loading()) {
            <div class="text-slate-400 text-sm">Loading app...</div>
          } @else if (error()) {
            <div class="bg-red-950 border border-red-900 text-red-200 rounded-lg p-4 text-sm">
              {{ error() }}
            </div>
          } @else {
            @if (app(); as currentApp) {
              @switch (section()) {
              @case ('overview') {
                <div class="space-y-6">
                  <div class="bg-slate-800 border border-slate-700 rounded-xl p-6 flex flex-col sm:flex-row sm:items-center sm:justify-between gap-4">
                    <div>
                      <h2 class="text-xl font-semibold text-slate-50">{{ currentApp.name }}</h2>
                      <p class="text-sm text-slate-400 mt-1">
                        Connect your web or Node app using the Flamebaze SDK or Firebase JS SDK.
                      </p>
                    </div>
                    <button
                      (click)="downloadSecrets()"
                      class="bg-sky-400 hover:bg-sky-300 text-slate-950 font-semibold text-sm px-4 py-2.5 rounded-lg shrink-0 transition-colors flex items-center gap-2"
                    >
                      <lucide-icon [img]="Download" [size]="15" aria-hidden="true"></lucide-icon>
                      Download Secrets JSON
                    </button>
                  </div>

                  @if (secrets(); as sec) {
                    <div class="bg-slate-800 border border-slate-700 rounded-xl p-6">
                      <div class="flex items-center justify-between mb-4">
                        <h3 class="text-sm font-semibold text-slate-200 uppercase tracking-wide">
                          SDK Configuration
                        </h3>
                        <div class="flex gap-2">
                          <button
                            (click)="sdkTab.set('firebase')"
                            [class]="sdkTab() === 'firebase' ? 'bg-slate-700 text-white px-3 py-1 rounded text-xs font-medium' : 'text-slate-400 hover:text-slate-200 px-3 py-1 rounded text-xs'"
                          >
                            Firebase JS SDK
                          </button>
                          <button
                            (click)="sdkTab.set('flamebaze')"
                            [class]="sdkTab() === 'flamebaze' ? 'bg-slate-700 text-white px-3 py-1 rounded text-xs font-medium' : 'text-slate-400 hover:text-slate-200 px-3 py-1 rounded text-xs'"
                          >
                            Secrets JSON
                          </button>
                        </div>
                      </div>

                      <pre class="bg-slate-950 border border-slate-800 rounded-lg p-4 text-xs font-mono text-sky-300 overflow-x-auto leading-relaxed">{{ sdkSnippet(sec) }}</pre>
                    </div>
                  }

                  <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-4">
                    <button (click)="selectSection('auth')" class="text-left bg-slate-800 hover:border-sky-400/60 border border-slate-700 rounded-xl p-5 transition-colors">
                      <div class="mb-3">
                        <lucide-icon [img]="ShieldCheck" [size]="24" class="text-sky-400" aria-hidden="true"></lucide-icon>
                      </div>
                      <div class="font-semibold text-slate-100 text-sm">Authentication</div>
                      <div class="text-xs text-slate-400 mt-1">Google, Email/Password, Mobile</div>
                    </button>
                    <button (click)="selectSection('flamestore')" class="text-left bg-slate-800 hover:border-sky-400/60 border border-slate-700 rounded-xl p-5 transition-colors">
                      <div class="mb-3">
                        <lucide-icon [img]="Database" [size]="24" class="text-sky-400" aria-hidden="true"></lucide-icon>
                      </div>
                      <div class="font-semibold text-slate-100 text-sm">Flamestore</div>
                      <div class="text-xs text-slate-400 mt-1">Document database &amp; rules</div>
                    </button>
                    <button (click)="selectSection('storage')" class="text-left bg-slate-800 hover:border-sky-400/60 border border-slate-700 rounded-xl p-5 transition-colors">
                      <div class="mb-3">
                        <lucide-icon [img]="HardDrive" [size]="24" class="text-sky-400" aria-hidden="true"></lucide-icon>
                      </div>
                      <div class="font-semibold text-slate-100 text-sm">Storage</div>
                      <div class="text-xs text-slate-400 mt-1">Object &amp; media buckets</div>
                    </button>
                    <button (click)="selectSection('functions')" class="text-left bg-slate-800 hover:border-sky-400/60 border border-slate-700 rounded-xl p-5 transition-colors">
                      <div class="mb-3">
                        <lucide-icon [img]="Zap" [size]="24" class="text-sky-400" aria-hidden="true"></lucide-icon>
                      </div>
                      <div class="font-semibold text-slate-100 text-sm">Functions</div>
                      <div class="text-xs text-slate-400 mt-1">Serverless triggers &amp; HTTP</div>
                    </button>
                  </div>
                </div>
              }
              @case ('auth') {
                <app-auth-panel
                  [projectId]="currentApp.project_id"
                  [authUrl]="secrets()?.flamebaze?.authUrl || ''"
                />
              }
              @case ('settings') {
                <div class="bg-slate-800 border border-slate-700 rounded-xl p-6 space-y-4">
                  <h2 class="text-lg font-semibold text-slate-100">Project Settings</h2>
                  <div class="grid grid-cols-1 sm:grid-cols-2 gap-4 text-sm">
                    <div class="bg-slate-900 border border-slate-800 rounded-lg p-4">
                      <div class="text-xs text-slate-400">App Name</div>
                      <div class="font-medium text-slate-100 mt-1">{{ currentApp.name }}</div>
                    </div>
                    <div class="bg-slate-900 border border-slate-800 rounded-lg p-4">
                      <div class="text-xs text-slate-400">Project ID</div>
                      <div class="font-mono text-sky-400 mt-1">{{ currentApp.project_id }}</div>
                    </div>
                    <div class="bg-slate-900 border border-slate-800 rounded-lg p-4">
                      <div class="text-xs text-slate-400">App ID</div>
                      <div class="font-mono text-slate-200 mt-1 break-all">{{ currentApp.id }}</div>
                    </div>
                    <div class="bg-slate-900 border border-slate-800 rounded-lg p-4">
                      <div class="text-xs text-slate-400">Web API Key</div>
                      <div class="font-mono text-slate-200 mt-1 break-all">{{ currentApp.api_key }}</div>
                    </div>
                  </div>
                  <div class="pt-2">
                    <button
                      (click)="downloadSecrets()"
                      class="bg-sky-400 hover:bg-sky-300 text-slate-950 font-semibold text-sm px-4 py-2 rounded-lg transition-colors flex items-center gap-2"
                    >
                      <lucide-icon [img]="Download" [size]="15" aria-hidden="true"></lucide-icon>
                      Download Secrets JSON
                    </button>
                  </div>
                </div>
              }
              @default {
                <div class="bg-slate-800 border border-slate-700 rounded-xl p-8">
                  <h2 class="text-lg font-semibold text-slate-100 capitalize mb-2">{{ sectionTitle() }}</h2>
                  <p class="text-sm text-slate-400">
                    The {{ sectionTitle() }} console view for <span class="font-mono text-slate-200">{{ currentApp.project_id }}</span> is ready to be connected to the backend endpoints.
                  </p>
                </div>
              }
            }
            }
          }
        </main>
      </div>
    </div>
  `,
})
export class AppWorkspaceComponent implements OnInit {
  private http = inject(HttpClient);
  private route = inject(ActivatedRoute);
  private router = inject(Router);

  readonly Flame = Flame;
  readonly Home = Home;
  readonly ShieldCheck = ShieldCheck;
  readonly Database = Database;
  readonly HardDrive = HardDrive;
  readonly Zap = Zap;
  readonly Settings = Settings;
  readonly Download = Download;

  app = signal<AppRecord | null>(null);
  secrets = signal<AppSecrets | null>(null);
  loading = signal(true);
  error = signal('');
  section = signal<SectionKey>('overview');
  sdkTab = signal<'firebase' | 'flamebaze'>('firebase');

  ngOnInit() {
    this.route.paramMap.subscribe((params) => {
      const projectId = params.get('projectId') || '';
      const sec = (params.get('section') as SectionKey) || 'overview';
      this.section.set(sec);
      if (projectId && (!this.app() || this.app()?.project_id !== projectId)) {
        this.loadApp(projectId);
      }
    });
  }

  private loadApp(projectId: string) {
    this.loading.set(true);
    this.error.set('');
    this.http.get<AppRecord>(`/_admin/apps/${encodeURIComponent(projectId)}`).subscribe({
      next: (app) => {
        this.app.set(app);
        this.loading.set(false);
        this.http.get<AppSecrets>(`/_admin/apps/${encodeURIComponent(projectId)}/secrets`).subscribe({
          next: (sec) => this.secrets.set(sec),
        });
      },
      error: (err) => {
        this.loading.set(false);
        if (err.status === 401) {
          this.router.navigate(['/login']);
          return;
        }
        this.error.set(err.error?.error || 'Failed to load app');
      },
    });
  }

  selectSection(sec: SectionKey) {
    const projectId = this.app()?.project_id;
    this.section.set(sec);
    if (projectId) {
      this.router.navigate(['/apps', projectId, sec]);
    }
  }

  navClass(sec: SectionKey): string {
    const base = 'w-full flex items-center gap-2.5 px-3 py-2 rounded-lg text-sm transition-colors text-left';
    return this.section() === sec
      ? `${base} bg-sky-500/15 text-sky-400 font-medium`
      : `${base} text-slate-300 hover:bg-slate-900 hover:text-white`;
  }

  sectionTitle(): string {
    const titles: Record<SectionKey, string> = {
      overview: 'Project Overview',
      auth: 'Authentication',
      flamestore: 'Flamestore',
      storage: 'Storage',
      functions: 'Functions',
      settings: 'Project Settings',
    };
    return titles[this.section()] || 'Project Overview';
  }

  sdkSnippet(sec: AppSecrets): string {
    if (this.sdkTab() === 'flamebaze') {
      return JSON.stringify(sec, null, 2);
    }
    const firebaseConfig = {
      apiKey: sec.apiKey,
      authDomain: sec.authDomain,
      projectId: sec.projectId,
      storageBucket: sec.storageBucket,
      appId: sec.appId,
    };
    return `import { initializeApp } from 'firebase/app';
import { getAuth, connectAuthEmulator } from 'firebase/auth';

const firebaseConfig = ${JSON.stringify(firebaseConfig, null, 2)};

const app = initializeApp(firebaseConfig);
const auth = getAuth(app);
connectAuthEmulator(auth, '${sec.flamebaze.authUrl}');`;
  }

  downloadSecrets() {
    const sec = this.secrets();
    if (!sec) return;
    const blob = new Blob([JSON.stringify(sec, null, 2)], { type: 'application/json' });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = `${sec.projectId}-secrets.json`;
    a.click();
    URL.revokeObjectURL(url);
  }
}
