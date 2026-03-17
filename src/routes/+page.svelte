<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import { onMount, onDestroy } from "svelte";
  import UsageBar from "$lib/UsageBar.svelte";
  import UsageChart from "$lib/UsageChart.svelte";

  // --- 型定義 ---
  interface UsageBucket { percent: number; reset_at: number | null }
  interface ExtraUsage  { used_usd: number; limit_usd: number | null }
  interface UsageData {
    window_5h: UsageBucket;
    window_7d: UsageBucket;
    window_7d_opus: UsageBucket | null;
    window_7d_sonnet: UsageBucket | null;
    extra: ExtraUsage | null;
    fetched_at: number;
  }
  interface HistoryPoint { timestamp: number; pct_5h: number; pct_7d: number }
  interface Settings { poll_interval_min: number; start_on_boot: boolean }

  type Theme = "default" | "eva";

  // --- 状態 ---
  let theme: Theme = $state("default");
  let authenticated = $state(false);
  let usage: UsageData | null = $state(null);
  let history: HistoryPoint[] = $state([]);
  let settings: Settings = $state({ poll_interval_min: 15, start_on_boot: false });
  let loading = $state(false);
  let error = $state("");
  let view: "main" | "no-auth" | "settings" = $state("main");

  // ポーリングタイマー・イベントリスナー
  let pollTimer: ReturnType<typeof setInterval> | null = null;
  let unlisten: (() => void) | null = null;

  // --- 初期化 ---
  onMount(async () => {
    theme = (localStorage.getItem("usagemon-theme") as Theme) ?? "default";
    settings = await invoke<Settings>("get_settings");
    unlisten = await listen("refresh-requested", () => refresh());

    const ok = await invoke<boolean>("get_auth_status");
    authenticated = ok;
    if (ok) {
      await refresh();
      startPolling();
    } else {
      view = "no-auth";
    }
  });

  onDestroy(() => {
    unlisten?.();
    if (pollTimer) clearInterval(pollTimer);
  });

  // --- データ取得 ---
  async function refresh() {
    loading = true;
    error = "";
    try {
      usage = await invoke<UsageData>("fetch_usage");
      history = await invoke<HistoryPoint[]>("get_history", {
        req: { duration_secs: 2592000 }, // 30日分
      });
      authenticated = true;
      if (view === "no-auth") view = "main";
    } catch (e: unknown) {
      const msg = String(e);
      error = msg;
      if (msg.includes("not found") || msg.includes("unauthorized")) {
        authenticated = false;
        usage = null;
        view = "no-auth";
        if (pollTimer) { clearInterval(pollTimer); pollTimer = null; }
      }
    } finally {
      loading = false;
    }
  }

  function startPolling() {
    if (pollTimer) clearInterval(pollTimer);
    const ms = settings.poll_interval_min * 60 * 1000;
    pollTimer = setInterval(refresh, ms);
  }

  // --- 設定 ---
  async function saveSettings() {
    localStorage.setItem("usagemon-theme", theme);
    await invoke("save_settings_cmd", { s: settings });
    startPolling();
    view = "main";
  }

  // --- 表示ユーティリティ ---
  function formatUpdated(ts: number): string {
    const diff = Math.floor(Date.now() / 1000) - ts;
    if (diff < 60)  return `${diff}s ago`;
    if (diff < 3600) return `${Math.floor(diff / 60)}m ago`;
    return `${Math.floor(diff / 3600)}h ago`;
  }
</script>

<div class="app" data-theme={theme}>

  <!-- ======== 未認証画面 ======== -->
  {#if view === "no-auth"}
    <div class="panel auth-panel">
      <div class="logo-row">
        <span class="app-name">usagemon</span>
      </div>
      <p class="description">
        Claude Code credentials not found.<br>
        Please log in to <strong>Claude Code</strong> first.
      </p>
      <p class="hint">After logging in, close and reopen this window.</p>
      <button class="btn-primary" onclick={refresh}>Retry</button>
      {#if error}
        <p class="error">{error}</p>
      {/if}
    </div>

  <!-- ======== 設定画面 ======== -->
  {:else if view === "settings"}
    <div class="panel">
      <div class="panel-header" data-tauri-drag-region>
        <button class="btn-icon" onclick={() => (view = "main")}>←</button>
        <span class="panel-title" data-tauri-drag-region>Settings</span>
      </div>

      <div class="setting-row">
        <label for="poll">Poll interval</label>
        <select id="poll" bind:value={settings.poll_interval_min}>
          <option value={5}>5 min</option>
          <option value={15}>15 min</option>
          <option value={30}>30 min</option>
          <option value={60}>60 min</option>
        </select>
      </div>

      <div class="setting-row">
        <label for="boot">Launch on startup</label>
        <input id="boot" type="checkbox" bind:checked={settings.start_on_boot} />
      </div>

      <div class="setting-row">
        <label>Theme</label>
        <div class="theme-switcher">
          <button
            class="theme-btn"
            class:theme-active={theme === "default"}
            onclick={() => (theme = "default")}
          >Default</button>
          <button
            class="theme-btn theme-btn-eva"
            class:theme-active={theme === "eva"}
            onclick={() => (theme = "eva")}
          >EVA</button>
        </div>
      </div>

      <div class="setting-actions">
        <button class="btn-primary" onclick={saveSettings}>Save</button>
      </div>
    </div>

  <!-- ======== メイン画面 ======== -->
  {:else}
    <div class="panel">
      <div class="panel-header" data-tauri-drag-region>
        <span class="app-name" data-tauri-drag-region>usagemon</span>
        <div class="header-actions">
          {#if loading}
            <span class="spinner"></span>
          {:else}
            <button class="btn-icon" onclick={refresh} title="Refresh now">↻</button>
          {/if}
          <button class="btn-icon" onclick={() => (view = "settings")} title="Settings">⚙</button>
        </div>
      </div>

      {#if error && usage}
        <p class="error-inline">{error}</p>
      {/if}

      {#if usage}
        <div class="usage-section">
          <UsageBar
            label="5h window"
            percent={usage.window_5h.percent}
            resetAt={usage.window_5h.reset_at}
          />
          <UsageBar
            label="7d window"
            percent={usage.window_7d.percent}
            resetAt={usage.window_7d.reset_at}
          />
          {#if usage.window_7d_opus}
            <UsageBar label="  Opus" percent={usage.window_7d_opus.percent} />
          {/if}
          {#if usage.window_7d_sonnet}
            <UsageBar label="  Sonnet" percent={usage.window_7d_sonnet.percent} />
          {/if}
          {#if usage.extra}
            <div class="extra-usage">
              <span class="label">Extra usage</span>
              <span class="amount">
                ${usage.extra.used_usd.toFixed(2)}
                {#if usage.extra.limit_usd}
                  / ${usage.extra.limit_usd.toFixed(2)}
                {/if}
              </span>
            </div>
          {/if}
        </div>

        <UsageChart data={history} {theme} />

        <div class="updated">
          Updated: {formatUpdated(usage.fetched_at)}
        </div>
      {:else if error}
        <p class="error">{error}</p>
        <button class="btn-link" onclick={refresh}>Retry</button>
      {:else if loading}
        <p class="loading-text">Loading...</p>
      {/if}
    </div>
  {/if}

</div>

<style>
  :global(*, *::before, *::after) { box-sizing: border-box; margin: 0; padding: 0; }

  /* ===== デフォルトテーマ変数 ===== */
  :global(:root) {
    --bg:         #111827;
    --bg-2:       #1f2937;
    --border:     #374151;
    --text:       #f3f4f6;
    --text-muted: #9ca3af;
    --text-faint: #6b7280;
    --accent:     #3b82f6;
    --accent-hover: #2563eb;
    --err:        #f87171;
    --bar-low:    #22c55e;
    --bar-mid:    #f59e0b;
    --bar-high:   #ef4444;
  }

  /* ===== EVA テーマ変数 ===== */
  :global([data-theme="eva"]) {
    --bg:         #000000;
    --bg-2:       #0a0800;
    --border:     #cc4400;
    --text:       #ffaa00;
    --text-muted: #cc7700;
    --text-faint: #885500;
    --accent:     #ff6600;
    --accent-hover: #ff4400;
    --accent-text: #000;
    --err:        #ff2233;
    --bar-low:    #ff9900;
    --bar-mid:    #ff6600;
    --bar-high:   #ff2233;
  }

  /* ===== EVA: スキャンライン ===== */
  :global([data-theme="eva"] .panel) {
    position: relative;
  }
  :global([data-theme="eva"] .panel::after) {
    content: '';
    position: absolute;
    inset: 0;
    background: repeating-linear-gradient(
      to bottom,
      transparent 0px,
      transparent 3px,
      rgba(0, 0, 0, 0.18) 3px,
      rgba(0, 0, 0, 0.18) 4px
    );
    pointer-events: none;
    z-index: 999;
  }

  /* ===== EVA: パネルボーダー・フォント ===== */
  :global([data-theme="eva"] .panel) {
    border: 1px solid var(--border);
    font-family: "Courier New", "Lucida Console", monospace;
  }
  :global([data-theme="eva"] .app-name) {
    font-family: "Courier New", monospace;

    text-transform: uppercase;
    color: var(--accent);
  }
  :global([data-theme="eva"] .panel-title) {
    font-family: "Courier New", monospace;

    color: var(--text);
  }

  /* ===== EVA: ボタン ===== */
  :global([data-theme="eva"] .btn-icon) {
    color: var(--text-faint);
    font-family: monospace;
  }
  :global([data-theme="eva"] .btn-icon:hover) {
    color: var(--accent);
    background: rgba(255,102,0,0.1);
  }
  :global([data-theme="eva"] .btn-primary) {
    background: transparent;
    color: var(--accent);
    border: 1px solid var(--accent);
    font-family: "Courier New", monospace;

  }
  :global([data-theme="eva"] .btn-primary:hover:not(:disabled)) {
    background: rgba(255,102,0,0.15);
  }
  :global([data-theme="eva"] .btn-link) {
    color: var(--accent);
    font-family: monospace;
  }

  /* ===== EVA: セレクト・チェックボックス ===== */
  :global([data-theme="eva"] .setting-row select) {
    background: #0a0800;
    border-color: var(--border);
    color: var(--text);
  }
  :global([data-theme="eva"] .setting-row label) {
    color: var(--text-muted);
    font-family: "Courier New", monospace;

  }
  :global([data-theme="eva"] .setting-row) {
    border-bottom-color: var(--border);
  }

  /* ===== EVA: エラー ===== */
  :global([data-theme="eva"] .error-inline) {
    background: rgba(255,34,51,0.1);
    border-color: rgba(255,34,51,0.4);
    color: var(--err);
    font-family: monospace;
  }
  :global([data-theme="eva"] .updated) {
    color: var(--text-faint);
    font-family: monospace;
  }

  :global(body) {
    background: var(--bg);
    color: var(--text);
    font-family: system-ui, -apple-system, sans-serif;
    font-size: 14px;
    overflow: hidden;
    user-select: none;
  }

  .app {
    width: 100vw;
    height: 100vh;
    display: flex;
    flex-direction: column;
  }

  .panel {
    flex: 1;
    padding: 16px;
    display: flex;
    flex-direction: column;
    overflow-y: auto;
  }

  /* --- ヘッダー --- */
  .panel-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: 16px;
  }

  .panel-title { font-size: 14px; font-weight: 600; color: var(--text); }

  .app-name {
    font-size: 15px;
    font-weight: 700;
    color: var(--text);
  }

  .header-actions { display: flex; gap: 4px; align-items: center; }

  .btn-icon {
    background: transparent;
    border: none;
    color: var(--text-faint);
    font-size: 16px;
    cursor: pointer;
    padding: 4px 6px;
    border-radius: 4px;
    transition: color 0.15s, background 0.15s;
  }
  .btn-icon:hover { color: var(--text); background: var(--bg-2); }

  /* --- Usage セクション --- */
  .usage-section { margin-bottom: 4px; }

  .extra-usage {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 8px 0;
    border-top: 1px solid var(--bg-2);
    margin-top: 4px;
  }
  .extra-usage .label { font-size: 12px; color: var(--text-muted); text-transform: uppercase; }
  .extra-usage .amount { font-size: 14px; font-weight: 600; color: var(--accent); font-variant-numeric: tabular-nums; }

  .updated { font-size: 11px; color: var(--text-faint); margin-top: 10px; text-align: right; }

  /* --- 未認証画面 --- */
  .auth-panel { justify-content: center; align-items: center; text-align: center; gap: 12px; }
  .logo-row { margin-bottom: 4px; }
  .description { color: var(--text-muted); font-size: 13px; line-height: 1.6; }
  .hint { color: var(--text-faint); font-size: 12px; }

  /* --- 設定画面 --- */
  .setting-row {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 10px 0;
    border-bottom: 1px solid var(--bg-2);
  }
  .setting-row label { color: var(--text-muted); font-size: 13px; }
  .setting-row select {
    background: var(--bg-2);
    border: 1px solid var(--border);
    color: var(--text);
    border-radius: 4px;
    padding: 4px 8px;
    font-size: 13px;
  }
  .setting-actions { display: flex; gap: 8px; margin-top: 16px; }

  .theme-switcher { display: flex; gap: 4px; }
  .theme-btn {
    padding: 3px 10px;
    font-size: 12px;
    border: 1px solid var(--border);
    border-radius: 4px;
    background: transparent;
    color: var(--text-faint);
    cursor: pointer;
    transition: all 0.15s;
  }
  .theme-btn:hover { color: var(--text-muted); }
  .theme-btn.theme-active {
    background: var(--accent);
    border-color: var(--accent);
    color: var(--accent-text, #fff);
  }
  .theme-btn-eva.theme-active {
    background: transparent;
    border-color: #ff6600;
    color: #ff6600;
    font-family: "Courier New", monospace;

    box-shadow: 0 0 6px rgba(255,102,0,0.4);
  }

  /* --- ボタン --- */
  .btn-primary {
    padding: 8px 16px;
    background: var(--accent);
    color: var(--accent-text, #fff);
    border: none;
    border-radius: 6px;
    font-size: 13px;
    font-weight: 500;
    cursor: pointer;
    transition: background 0.15s;
    width: 100%;
  }
  .btn-primary:hover:not(:disabled) { background: var(--accent-hover); }
  .btn-primary:disabled { opacity: 0.5; cursor: not-allowed; }

  .btn-link {
    background: transparent;
    border: none;
    color: var(--accent);
    font-size: 12px;
    cursor: pointer;
    padding: 4px;
  }
  .btn-link:hover { text-decoration: underline; }

  /* --- その他 --- */
  .error { color: var(--err); font-size: 12px; margin-top: 8px; }
  .error-inline {
    color: var(--err);
    font-size: 11px;
    background: color-mix(in srgb, var(--err) 10%, transparent);
    border: 1px solid color-mix(in srgb, var(--err) 30%, transparent);
    border-radius: 4px;
    padding: 4px 8px;
    margin-bottom: 8px;
  }
  .loading-text { color: var(--text-faint); text-align: center; margin-top: 32px; }

  .spinner {
    display: inline-block;
    width: 14px;
    height: 14px;
    border: 2px solid var(--border);
    border-top-color: var(--accent);
    border-radius: 50%;
    animation: spin 0.7s linear infinite;
  }
  @keyframes spin { to { transform: rotate(360deg); } }
</style>
