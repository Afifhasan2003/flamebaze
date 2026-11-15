import { Component, signal } from '@angular/core';
import { CommonModule } from '@angular/common';

@Component({
  selector: 'app-no-admin',
  standalone: true,
  imports: [CommonModule],
  template: `
    <div class="container">
      <div class="card">
        <div class="badge">Bootstrap Required</div>
        <h1>No Administrator Configured</h1>
        <p>Flamebase does not use default credentials. Create your initial admin account using the host CLI:</p>
        
        <div class="command-box">
          <code>flamebase-console admin create &lt;username&gt;</code>
          <button (click)="copyCommand()" class="btn-copy">
            {{ copied() ? 'Copied!' : 'Copy' }}
          </button>
        </div>

        <p class="footnote">After creating the account, reload this page to sign in.</p>
        <button (click)="reload()" class="btn-reload">Reload Page</button>
      </div>
    </div>
  `,
  styles: [`
    .container {
      display: flex;
      align-items: center;
      justify-content: center;
      min-height: 100vh;
      width: 100vw;
      padding: 1rem;
    }
    .card {
      background-color: #1e293b;
      padding: 2.5rem;
      border-radius: 12px;
      border: 1px solid #334155;
      max-width: 520px;
      width: 100%;
      text-align: center;
    }
    .badge {
      display: inline-block;
      background-color: #f59e0b;
      color: #78350f;
      font-size: 0.75rem;
      font-weight: 700;
      text-transform: uppercase;
      padding: 0.25rem 0.75rem;
      border-radius: 9999px;
      margin-bottom: 1.25rem;
    }
    h1 {
      font-size: 1.5rem;
      font-weight: 600;
      margin-bottom: 0.75rem;
      color: #f1f5f9;
    }
    p {
      color: #94a3b8;
      font-size: 0.95rem;
      line-height: 1.5;
      margin-bottom: 1.5rem;
    }
    .command-box {
      background-color: #0f172a;
      border: 1px solid #334155;
      border-radius: 8px;
      padding: 0.75rem 1rem;
      display: flex;
      align-items: center;
      justify-content: space-between;
      margin-bottom: 1.5rem;
    }
    code {
      font-family: "JetBrains Mono", monospace;
      color: #38bdf8;
      font-size: 0.9rem;
    }
    .btn-copy {
      background-color: #334155;
      color: #e2e8f0;
      border: none;
      padding: 0.35rem 0.75rem;
      border-radius: 6px;
      font-size: 0.8rem;
    }
    .btn-copy:hover {
      background-color: #475569;
    }
    .footnote {
      font-size: 0.85rem;
      color: #64748b;
      margin-bottom: 1rem;
    }
    .btn-reload {
      background-color: #38bdf8;
      color: #0f172a;
      border: none;
      padding: 0.65rem 1.25rem;
      border-radius: 6px;
      font-weight: 600;
      font-size: 0.9rem;
    }
    .btn-reload:hover {
      background-color: #7dd3fc;
    }
  `]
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
