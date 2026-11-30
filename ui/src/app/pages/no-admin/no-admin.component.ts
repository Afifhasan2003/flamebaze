import { Component, signal } from '@angular/core';
import { CommonModule } from '@angular/common';

@Component({
  selector: 'app-no-admin',
  standalone: true,
  imports: [CommonModule],
  template: `
    <div class="flex items-center justify-center min-h-screen w-full p-4">
      <div class="bg-slate-800 p-10 rounded-xl border border-slate-700 max-w-lg w-full text-center">
        <div class="inline-block bg-amber-500 text-amber-950 text-xs font-bold uppercase px-3 py-1 rounded-full mb-5">
          Bootstrap Required
        </div>
        <h1 class="text-2xl font-semibold mb-3 text-slate-100">No Administrator Configured</h1>
        <p class="text-slate-400 text-sm leading-relaxed mb-6">
          Flamebase does not use default credentials. Create your initial admin account using the host CLI:
        </p>

        <div class="bg-slate-900 border border-slate-700 rounded-lg px-4 py-3 flex items-center justify-between mb-6 gap-3">
          <code class="font-mono text-sky-400 text-sm truncate">flamebase-console admin create &lt;username&gt;</code>
          <button
            (click)="copyCommand()"
            class="bg-slate-700 hover:bg-slate-600 text-slate-200 px-3 py-1.5 rounded-md text-xs shrink-0 transition-colors"
          >
            {{ copied() ? 'Copied!' : 'Copy' }}
          </button>
        </div>

        <p class="text-xs text-slate-500 mb-4">After creating the account, reload this page to sign in.</p>
        <button
          (click)="reload()"
          class="bg-sky-400 hover:bg-sky-300 text-slate-900 px-5 py-2.5 rounded-md font-semibold text-sm transition-colors"
        >
          Reload Page
        </button>
      </div>
    </div>
  `,
})
export class NoAdminComponent {
  copied = signal(false);

  copyCommand() {
    navigator.clipboard.writeText('flamebase-console admin create admin');
    this.copied.set(true);
    setTimeout(() => this.copied.set(false), 2000);
  }

  reload() {
    window.location.reload();
  }
}
