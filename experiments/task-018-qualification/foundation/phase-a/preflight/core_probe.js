// Runs only in the hidden disposable Core WebView. Read-only application IPC.
(() => {
  const start = Date.now();
  async function probe() {
    if (!document.getElementById('root')?.childElementCount || !window.__TAURI_INTERNALS__?.invoke) {
      if (Date.now() - start < 45000) setTimeout(probe, 100);
      return;
    }
    const invoke = window.__TAURI_INTERNALS__.invoke;
    try {
      const status = await invoke('database_status');
      const raw = await invoke('load_raw_user_turns');
      const structured = await invoke('load_structured_history');
      await invoke('phase_a_core_probe', { ui: {
        rendered: true, schemaVersion: status.schemaVersion,
        rawTurns: raw.length, contexts: structured.contexts.length,
        probeKind: 'READ_ONLY_STARTUP_BINDING_CHECK_NOT_PHASE_A_MEASUREMENT'
      }});
    } catch { /* No personal data or arbitrary error text is written to console/logs. Launcher times out. */ }
  }
  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', probe, { once: true });
  else probe();
})();
