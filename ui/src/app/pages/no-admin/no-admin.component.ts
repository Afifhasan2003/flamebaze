import { Component, inject, OnInit, signal } from '@angular/core';
import { CommonModule } from '@angular/common';
import { Router } from '@angular/router';
import { ConfigService } from '../../config.service';
import { LucideAngularModule, Copy, Check, AlertTriangle, RefreshCw, Terminal } from 'lucide-angular';

@Component({
  selector: 'app-no-admin',
  standalone: true,
  imports: [CommonModule, LucideAngularModule],
  template: `
    <div class="relative flex items-center justify-center min-h-screen w-full p-4 overflow-hidden bg-slate-950">
      <div class="pointer-events-none absolute -top-40 left-1/2 -translate-x-1/2 w-[640px] h-[360px] rounded-full bg-gradient-to-tr from-amber-500/15 via-orange-500/10 to-transparent blur-3xl"></div>

      <div class="relative bg-slate-900/90 backdrop-blur-xl p-8 sm:p-10 rounded-2xl border border-slate-800 shadow-2xl shadow-black/60 max-w-lg w-full text-center">
        <div class="inline-flex items-center gap-1.5 bg-amber-500/15 border border-amber-500/30 text-amber-300 text-xs font-semibold uppercase tracking-wider px-3 py-1 rounded-full mb-5">
          <lucide-icon [img]="AlertTriangle" [size]="14" aria-hidden="true"></lucide-icon>
          <span>Bootstrap Required</span>
        </div>
        <h1 class="text-2xl font-semibold tracking-tight mb-2 text-slate-50">No Administrator Configured</h1>
        <p class="text-slate-400 text-sm leading-relaxed mb-6">
          Flamebaze ships with zero default credentials. Create your initial admin account from the host terminal:
        </p>

        <div class="bg-slate-950 border border-slate-800 rounded-xl px-4 py-3 flex items-center justify-between mb-6 gap-3">
          <div class="flex items-center gap-2.5 min-w-0">
            <lucide-icon [img]="Terminal" [size]="15" class="text-slate-500 shrink-0" aria-hidden="true"></lucide-icon>
            <code class="font-mono text-sky-400 text-sm truncate">flamebaze admin create &lt;username&gt;</code>
          </div>
          <button
            (click)="copyCommand()"
            class="bg-slate-800 hover:bg-slate-700 border border-slate-700 text-slate-200 px-3 py-1.5 rounded-lg text-xs font-medium shrink-0 transition-colors flex items-center gap-1.5"
          >
            @if (copied()) {
              <lucide-icon [img]="Check" [size]="13" class="text-emerald-400" aria-hidden="true"></lucide-icon>
              <span>Copied</span>
            } @else {
              <lucide-icon [img]="Copy" [size]="13" aria-hidden="true"></lucide-icon>
              <span>Copy</span>
            }
          </button>
        </div>

        <p class="text-xs text-slate-500 mb-5">After creating the account, check again to continue to sign in.</p>
        @if (stillMissing()) {
          <div class="bg-amber-950/60 border border-amber-900/70 text-amber-300 text-xs px-3 py-2 rounded-lg mb-4">
            No administrator found yet. Run the command above and try again.
          </div>
        }
        <button
          (click)="reload()"
          [disabled]="checking()"
          class="bg-sky-400 hover:bg-sky-300 disabled:opacity-60 text-slate-950 px-5 py-2.5 rounded-lg font-semibold text-sm transition-colors inline-flex items-center gap-2"
        >
          <lucide-icon [img]="RefreshCw" [size]="15" [class]="checking() ? 'animate-spin' : ''" aria-hidden="true"></lucide-icon>
          <span>{{ checking() ? 'Checking...' : 'Check & Continue' }}</span>
        </button>
      </div>
    </div>
  `,
})
export class NoAdminComponent implements OnInit {
  private configService = inject(ConfigService);
  private router = inject(Router);

  readonly Copy = Copy;
  readonly Check = Check;
  readonly AlertTriangle = AlertTriangle;
  readonly RefreshCw = RefreshCw;
  readonly Terminal = Terminal;

  copied = signal(false);
  checking = signal(false);
  stillMissing = signal(false);

  ngOnInit() {
    this.checkAdmin(false);
  }

  copyCommand() {
    navigator.clipboard.writeText('flamebaze admin create admin');
    this.copied.set(true);
    setTimeout(() => this.copied.set(false), 2000);
  }

  reload() {
    this.checkAdmin(true);
  }

  private checkAdmin(showFeedback: boolean) {
    if (showFeedback) {
      this.checking.set(true);
      this.stillMissing.set(false);
    }
    this.configService.loadConfig().subscribe({
      next: (cfg) => {
        this.checking.set(false);
        if (cfg.has_admin) {
          this.router.navigate(['/']);
        } else if (showFeedback) {
          this.stillMissing.set(true);
        }
      },
      error: () => {
        this.checking.set(false);
      },
    });
  }
}
