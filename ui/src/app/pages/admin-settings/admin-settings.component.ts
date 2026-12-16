import { Component, inject, OnInit, signal } from '@angular/core';
import { CommonModule } from '@angular/common';
import { FormsModule } from '@angular/forms';
import { HttpClient } from '@angular/common/http';
import { Router, RouterLink } from '@angular/router';
import {
  LucideAngularModule,
  Flame,
  LayoutGrid,
  Settings,
  HardDrive,
  Cloud,
  CheckCircle2,
  AlertTriangle,
  Wifi,
} from 'lucide-angular';

interface StorageSettingsResponse {
  provider: 'local' | 's3' | 'r2';
  maxStorageBytes: number;
  maxFileSizeBytes: number;
  minFreeDiskBytes: number;
  endpointUrl: string;
  region: string;
  backingBucket: string;
  accessKeyId: string;
  hasSecret: boolean;
  updatedAt: string;
}

@Component({
  selector: 'app-admin-settings',
  standalone: true,
  imports: [CommonModule, FormsModule, RouterLink, LucideAngularModule],
  template: `
    <div class="flex h-screen w-full overflow-hidden bg-slate-950 text-slate-50">
      <!-- Sidebar -->
      <aside class="w-64 shrink-0 h-full overflow-y-auto bg-slate-950 border-r border-slate-800/80 flex flex-col">
        <div class="h-14 px-5 border-b border-slate-800/80 flex items-center gap-2.5 font-semibold text-base text-slate-50">
          <div class="w-7 h-7 rounded-lg bg-gradient-to-br from-orange-500/25 to-amber-500/10 border border-orange-500/30 flex items-center justify-center">
            <lucide-icon [img]="Flame" class="text-orange-400" [size]="16" aria-hidden="true"></lucide-icon>
          </div>
          <span class="tracking-tight">Flamebaze</span>
          <span class="ml-auto text-[10px] font-mono uppercase px-1.5 py-0.5 rounded bg-slate-800 text-slate-400 border border-slate-700/80">Console</span>
        </div>

        <nav class="flex-1 p-3 space-y-1">
          <a
            routerLink="/"
            class="flex items-center gap-2.5 px-3 py-2 rounded-lg text-sm text-slate-300 hover:bg-slate-900 hover:text-white transition-colors"
          >
            <lucide-icon [img]="LayoutGrid" [size]="16" aria-hidden="true"></lucide-icon>
            <span>Projects</span>
          </a>
          <a
            routerLink="/settings"
            class="flex items-center gap-2.5 px-3 py-2 rounded-lg text-sm bg-sky-500/10 text-sky-400 border border-sky-500/20 font-medium"
          >
            <lucide-icon [img]="Settings" [size]="16" aria-hidden="true"></lucide-icon>
            <span>Admin Settings</span>
          </a>
        </nav>
      </aside>

      <!-- Main -->
      <div class="flex-1 flex flex-col min-w-0 overflow-y-auto">
        <header class="h-14 shrink-0 px-8 border-b border-slate-800/80 flex items-center justify-between bg-slate-900/50">
          <h1 class="text-base font-semibold text-slate-100">Admin Settings</h1>
        </header>

        <main class="p-8 max-w-4xl w-full space-y-6">
          @if (loading()) {
            <div class="text-sm text-slate-400">Loading storage settings...</div>
          } @else {
            <div class="bg-slate-900 border border-slate-800 rounded-xl p-6 space-y-6">
              <div class="flex items-start gap-3 border-b border-slate-800 pb-4">
                <div class="p-2 rounded-lg bg-sky-500/10 text-sky-400">
                  <lucide-icon [img]="HardDrive" [size]="20" aria-hidden="true"></lucide-icon>
                </div>
                <div>
                  <h2 class="text-lg font-semibold text-slate-100">Storage Provider & Limits</h2>
                  <p class="text-xs text-slate-400 mt-0.5">
                    Configure where Flamebaze Storage persists object bytes and enforce local quota limits.
                  </p>
                </div>
              </div>

              @if (error()) {
                <div class="bg-red-950 border border-red-900 text-red-200 rounded-lg p-3 text-sm">
                  {{ error() }}
                </div>
              }
              @if (saved()) {
                <div class="bg-emerald-950/70 border border-emerald-800 text-emerald-200 rounded-lg p-3 text-sm flex items-center gap-2">
                  <lucide-icon [img]="CheckCircle2" [size]="16" class="text-emerald-400" aria-hidden="true"></lucide-icon>
                  <span>Storage settings saved.</span>
                </div>
              }

              <!-- Provider Selector -->
              <div class="space-y-2">
                <label class="block text-xs font-medium text-slate-300">Storage Provider</label>
                <div class="grid grid-cols-1 sm:grid-cols-3 gap-3">
                  <button
                    type="button"
                    (click)="provider = 'local'"
                    [class]="providerCardClass('local')"
                  >
                    <lucide-icon [img]="HardDrive" [size]="18" aria-hidden="true"></lucide-icon>
                    <div class="text-left">
                      <div class="text-sm font-medium">Local Filesystem</div>
                      <div class="text-[11px] text-slate-400">Single-node disk storage</div>
                    </div>
                  </button>
                  <button
                    type="button"
                    (click)="provider = 's3'"
                    [class]="providerCardClass('s3')"
                  >
                    <lucide-icon [img]="Cloud" [size]="18" aria-hidden="true"></lucide-icon>
                    <div class="text-left">
                      <div class="text-sm font-medium">AWS S3</div>
                      <div class="text-[11px] text-slate-400">Amazon S3 or compatible</div>
                    </div>
                  </button>
                  <button
                    type="button"
                    (click)="provider = 'r2'"
                    [class]="providerCardClass('r2')"
                  >
                    <lucide-icon [img]="Cloud" [size]="18" aria-hidden="true"></lucide-icon>
                    <div class="text-left">
                      <div class="text-sm font-medium">Cloudflare R2</div>
                      <div class="text-[11px] text-slate-400">Zero-egress object store</div>
                    </div>
                  </button>
                </div>
              </div>

              <!-- Local Limits -->
              <div class="grid grid-cols-1 sm:grid-cols-3 gap-4 pt-2 border-t border-slate-800">
                <div>
                  <label class="block text-xs font-medium text-slate-300 mb-1.5">Max Storage Limit (MB)</label>
                  <input
                    type="number"
                    min="1"
                    [(ngModel)]="maxStorageMb"
                    class="w-full bg-slate-950 border border-slate-700 focus:border-sky-400 rounded-lg px-3 py-2 text-sm text-slate-100 outline-none font-mono"
                  />
                </div>
                <div>
                  <label class="block text-xs font-medium text-slate-300 mb-1.5">Max File Size (MB)</label>
                  <input
                    type="number"
                    min="1"
                    [(ngModel)]="maxFileSizeMb"
                    class="w-full bg-slate-950 border border-slate-700 focus:border-sky-400 rounded-lg px-3 py-2 text-sm text-slate-100 outline-none font-mono"
                  />
                </div>
                <div>
                  <label class="block text-xs font-medium text-slate-300 mb-1.5">Min Free Disk (MB)</label>
                  <input
                    type="number"
                    min="0"
                    [(ngModel)]="minFreeDiskMb"
                    class="w-full bg-slate-950 border border-slate-700 focus:border-sky-400 rounded-lg px-3 py-2 text-sm text-slate-100 outline-none font-mono"
                  />
                </div>
              </div>

              <!-- S3 / R2 Configuration -->
              @if (provider !== 'local') {
                <div class="space-y-4 pt-4 border-t border-slate-800">
                  <h3 class="text-sm font-semibold text-slate-200">
                    {{ provider === 'r2' ? 'Cloudflare R2 Credentials' : 'Amazon S3 Credentials' }}
                  </h3>
                  <div class="grid grid-cols-1 sm:grid-cols-2 gap-4">
                    <div>
                      <label class="block text-xs font-medium text-slate-300 mb-1.5">
                        Endpoint URL {{ provider === 'r2' ? '(required)' : '(optional)' }}
                      </label>
                      <input
                        type="text"
                        [(ngModel)]="endpointUrl"
                        [placeholder]="provider === 'r2' ? 'https://<account_id>.r2.cloudflarestorage.com' : 'https://s3.us-east-1.amazonaws.com'"
                        class="w-full bg-slate-950 border border-slate-700 focus:border-sky-400 rounded-lg px-3 py-2 text-sm text-slate-100 placeholder-slate-500 outline-none font-mono"
                      />
                    </div>
                    <div>
                      <label class="block text-xs font-medium text-slate-300 mb-1.5">Region</label>
                      <input
                        type="text"
                        [(ngModel)]="region"
                        [placeholder]="provider === 'r2' ? 'auto' : 'us-east-1'"
                        class="w-full bg-slate-950 border border-slate-700 focus:border-sky-400 rounded-lg px-3 py-2 text-sm text-slate-100 placeholder-slate-500 outline-none font-mono"
                      />
                    </div>
                    <div>
                      <label class="block text-xs font-medium text-slate-300 mb-1.5">Backing Bucket</label>
                      <input
                        type="text"
                        [(ngModel)]="backingBucket"
                        placeholder="my-flamebaze-objects"
                        class="w-full bg-slate-950 border border-slate-700 focus:border-sky-400 rounded-lg px-3 py-2 text-sm text-slate-100 placeholder-slate-500 outline-none font-mono"
                      />
                    </div>
                    <div>
                      <label class="block text-xs font-medium text-slate-300 mb-1.5">Access Key ID</label>
                      <input
                        type="text"
                        [(ngModel)]="accessKeyId"
                        placeholder="AKIA..."
                        class="w-full bg-slate-950 border border-slate-700 focus:border-sky-400 rounded-lg px-3 py-2 text-sm text-slate-100 placeholder-slate-500 outline-none font-mono"
                      />
                    </div>
                    <div class="sm:col-span-2">
                      <label class="block text-xs font-medium text-slate-300 mb-1.5">Secret Access Key</label>
                      <input
                        type="password"
                        [(ngModel)]="secretAccessKey"
                        [placeholder]="hasSecret() ? '•••••••• (saved — leave blank to keep existing)' : 'Enter secret key'"
                        class="w-full bg-slate-950 border border-slate-700 focus:border-sky-400 rounded-lg px-3 py-2 text-sm text-slate-100 placeholder-slate-500 outline-none font-mono"
                      />
                    </div>
                  </div>
                </div>
              }

              @if (testResult(); as tr) {
                <div
                  [class]="tr.ok
                    ? 'bg-emerald-950/70 border border-emerald-800 text-emerald-200 rounded-lg p-3 text-sm flex items-center gap-2'
                    : 'bg-amber-950/70 border border-amber-800 text-amber-200 rounded-lg p-3 text-sm flex items-center gap-2'"
                >
                  <lucide-icon
                    [img]="tr.ok ? CheckCircle2 : AlertTriangle"
                    [size]="16"
                    aria-hidden="true"
                  ></lucide-icon>
                  <span>{{ tr.message }}</span>
                </div>
              }

              <div class="flex items-center justify-end gap-3 pt-2">
                @if (provider !== 'local') {
                  <button
                    type="button"
                    (click)="testConnection()"
                    [disabled]="testing()"
                    class="bg-slate-800 hover:bg-slate-700 disabled:opacity-50 border border-slate-700 text-slate-200 font-medium text-sm px-4 py-2 rounded-lg transition-colors flex items-center gap-2"
                  >
                    <lucide-icon [img]="Wifi" [size]="15" aria-hidden="true"></lucide-icon>
                    <span>{{ testing() ? 'Testing...' : 'Test Connection' }}</span>
                  </button>
                }
                <button
                  type="button"
                  (click)="saveSettings()"
                  [disabled]="saving()"
                  class="bg-sky-400 hover:bg-sky-300 disabled:opacity-50 text-slate-950 font-semibold text-sm px-5 py-2 rounded-lg transition-colors"
                >
                  {{ saving() ? 'Saving...' : 'Save Storage Settings' }}
                </button>
              </div>
            </div>
          }
        </main>
      </div>
    </div>
  `,
})
export class AdminSettingsComponent implements OnInit {
  private http = inject(HttpClient);
  private router = inject(Router);

  readonly Flame = Flame;
  readonly LayoutGrid = LayoutGrid;
  readonly Settings = Settings;
  readonly HardDrive = HardDrive;
  readonly Cloud = Cloud;
  readonly CheckCircle2 = CheckCircle2;
  readonly AlertTriangle = AlertTriangle;
  readonly Wifi = Wifi;

  loading = signal(true);
  saving = signal(false);
  testing = signal(false);
  saved = signal(false);
  error = signal('');
  hasSecret = signal(false);
  testResult = signal<{ ok: boolean; message: string } | null>(null);

  provider: 'local' | 's3' | 'r2' = 'local';
  maxStorageMb = 10240;
  maxFileSizeMb = 100;
  minFreeDiskMb = 1024;
  endpointUrl = '';
  region = 'us-east-1';
  backingBucket = '';
  accessKeyId = '';
  secretAccessKey = '';

  ngOnInit() {
    this.http.get<StorageSettingsResponse>('/api/admin/settings/storage').subscribe({
      next: (res) => {
        this.applyResponse(res);
        this.loading.set(false);
      },
      error: (err) => {
        this.loading.set(false);
        if (err.status === 401) {
          this.router.navigate(['/login']);
          return;
        }
        this.error.set(err.error?.error || 'Failed to load storage settings');
      },
    });
  }

  private applyResponse(res: StorageSettingsResponse) {
    this.provider = res.provider || 'local';
    this.maxStorageMb = Math.max(1, Math.round(res.maxStorageBytes / (1024 * 1024)));
    this.maxFileSizeMb = Math.max(1, Math.round(res.maxFileSizeBytes / (1024 * 1024)));
    this.minFreeDiskMb = Math.max(0, Math.round(res.minFreeDiskBytes / (1024 * 1024)));
    this.endpointUrl = res.endpointUrl || '';
    this.region = res.region || 'us-east-1';
    this.backingBucket = res.backingBucket || '';
    this.accessKeyId = res.accessKeyId || '';
    this.hasSecret.set(!!res.hasSecret);
    this.secretAccessKey = '';
  }

  private buildPayload() {
    return {
      provider: this.provider,
      maxStorageBytes: Math.max(1, this.maxStorageMb) * 1024 * 1024,
      maxFileSizeBytes: Math.max(1, this.maxFileSizeMb) * 1024 * 1024,
      minFreeDiskBytes: Math.max(0, this.minFreeDiskMb) * 1024 * 1024,
      endpointUrl: this.endpointUrl.trim(),
      region: this.region.trim(),
      backingBucket: this.backingBucket.trim(),
      accessKeyId: this.accessKeyId.trim(),
      secretAccessKey: this.secretAccessKey.trim() || null,
    };
  }

  providerCardClass(p: 'local' | 's3' | 'r2'): string {
    const base = 'flex items-center gap-3 p-3.5 rounded-lg border transition-colors';
    return this.provider === p
      ? `${base} bg-sky-500/10 border-sky-400 text-sky-300`
      : `${base} bg-slate-950 border-slate-800 text-slate-300 hover:border-slate-700`;
  }

  testConnection() {
    this.testing.set(true);
    this.testResult.set(null);
    this.http
      .post<{ ok: boolean; message: string }>('/api/admin/settings/storage/test', this.buildPayload())
      .subscribe({
        next: (res) => {
          this.testing.set(false);
          this.testResult.set(res);
        },
        error: (err) => {
          this.testing.set(false);
          this.testResult.set({
            ok: false,
            message: err.error?.error || 'Connection test failed',
          });
        },
      });
  }

  saveSettings() {
    this.saving.set(true);
    this.saved.set(false);
    this.error.set('');
    this.http
      .put<StorageSettingsResponse>('/api/admin/settings/storage', this.buildPayload())
      .subscribe({
        next: (res) => {
          this.applyResponse(res);
          this.saving.set(false);
          this.saved.set(true);
        },
        error: (err) => {
          this.saving.set(false);
          this.error.set(err.error?.error || 'Failed to save storage settings');
        },
      });
  }
}
