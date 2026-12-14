// E2E smoke test against a running Flamebaze Console instance.
// Usage: CONSOLE_URL=http://127.0.0.1:4000 node e2e/smoke.mjs
const baseUrl = process.env.CONSOLE_URL || 'http://127.0.0.1:4000';

async function main() {
  const health = await fetch(`${baseUrl}/healthz`);
  if (!health.ok) {
    throw new Error(`/healthz failed: ${health.status}`);
  }

  const cfgRes = await fetch(`${baseUrl}/api/config`);
  if (!cfgRes.ok) {
    throw new Error(`/api/config failed: ${cfgRes.status}`);
  }
  const cfg = await cfgRes.json();
  if (typeof cfg.has_admin !== 'boolean') {
    throw new Error('Expected boolean has_admin in /api/config');
  }

  const indexRes = await fetch(`${baseUrl}/`);
  if (!indexRes.ok) {
    throw new Error(`GET / failed: ${indexRes.status}`);
  }

  console.log('Console E2E smoke check passed:', { baseUrl, has_admin: cfg.has_admin });
}

main().catch((err) => {
  console.error(err);
  process.exit(1);
});
