import { Component, inject, OnInit, signal } from '@angular/core';
import { CommonModule } from '@angular/common';
import { Router } from '@angular/router';
import { ConfigService } from '../../config.service';
import { LucideAngularModule, Copy, Check, AlertTriangle } from 'lucide-angular';

@Component({
  selector: 'app-no-admin',
  standalone: true,
  imports: [CommonModule, LucideAngularModule],
  template: `
    <div class="flex items-center justify-center min-h-screen w-full p-4">
      <div class="bg-slate-800 p-10 rounded-xl border border-slate-700 max-w-lg w-full text-center">
        <div class="inline-block bg-amber-500 text-amber-950 text-xs font-bold uppercase px-3 py-1 rounded-full mb-5">
          <lucide-icon [img]="AlertTriangle" [size]="16" class="inline-block mr-1 align-text-bottom" aria-hidden="true"></lucide-icon>
          Bootstrap Required
        </div>
        <h1 class="text-2xl font-semibold mb-3 text-slate-100">No Administrator Configured</h1>
        <p class="text-slate-400 text-sm leading-relaxed mb-6">
          Flamebaze does not use default credentials. Create your initial admin account using the host CLI:
        </p>

        <div class="bg-slate-900 border border-slate-700 rounded-lg px-4 py-3 flex items-center justify-between mb-6 gap-3">
          <code class="font-mono text-sky-400 text-sm truncate">flamebaze-console admin create &lt;username&gt;</code>
          <button
            (click)="copyCommand()"
            class="bg-slate-700 hover:bg-slate-600 text-slate-200 px-3 py-1.5 rounded-md text-xs shrink-0 transition-colors flex items-center gap-1.5"
          >
            @if (copied()) {
              <lucide-icon [img]="Check" [size]="13" aria-hidden="true"></lucide-icon>
              Copied!
            } @else {
              <lucide-icon [img]="Copy" [size]="13" aria-hidden="true"></lucide-icon>
              Copy
            }
          </button>
        </div>

        <p class="text-xs text-slate-500 mb-4">After creating the account, reload this page to sign in.</p>
        @if (stillMissing()) {
          <p class="text-xs text-amber-400 mb-3">No administrator found yet. Create one with the command above and try again.</p>
        }
        <button
          (click)="reload()"
          [disabled]="checking()"
          class="bg-sky-400 hover:bg-sky-300 disabled:opacity-60 text-slate-900 px-5 py-2.5 rounded-md font-semibold text-sm transition-colors"
        >
          {{ checking() ? 'Checking...' : 'Reload Page' }}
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

  copied = signal(false);
  checking = signal(false);
  stillMissing = signal(false);

  ngOnInit() {
    this.checkAdmin(false);
  }

  copyCommand() {
    navigator.clipboard.writeText('flamebaze-console admin create admin');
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
