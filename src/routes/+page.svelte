<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import { openUrl } from "@tauri-apps/plugin-opener";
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

  // --- 状態 ---
  let authenticated = $state(false);
  let usage: UsageData | null = $state(null);
  let history: HistoryPoint[] = $state([]);
  let settings: Settings = $state({ poll_interval_min: 15, start_on_boot: false });
  let loading = $state(false);
  let error = $state("");
  let view: "main" | "auth" | "settings" = $state("main");

  // 認証フロー用
  let authCode = $state("");
  let authUrl = $state("");

  // ポーリングタイマー・イベントリスナー
  let pollTimer: ReturnType<typeof setInterval> | null = null;
  let unlisten: (() => void) | null = null;

  // --- 初期化 ---
  onMount(async () => {
    await checkAuth();
    settings = await invoke<Settings>("get_settings");

    // トレイからのリフレッシュ要求を受け取る
    unlisten = await listen("refresh-requested", () => refresh());

    startPolling();
  });

  async function checkAuth() {
    const { authenticated: a } = await invoke<{ authenticated: boolean }>("get_auth_status");
    authenticated = a;
    if (authenticated) {
      await refresh();
    } else {
      view = "auth";
    }
  }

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
    } catch (e: unknown) {
      const msg = String(e);
      error = msg;
      // 認証切れ (バックエンドがクレデンシャルをクリア済み)
      if (msg.includes("unauthorized")) {
        authenticated = false;
        usage = null;
        view = "auth";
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

  // --- 認証フロー ---
  async function beginAuth() {
    const { auth_url } = await invoke<{ auth_url: string }>("start_auth");
    authUrl = auth_url;
    await openUrl(authUrl);
  }

  async function submitCode() {
    error = "";
    try {
      await invoke("complete_auth", { code: authCode.trim() });
      authenticated = true;
      view = "main";
      authCode = "";
      await refresh();
      startPolling();
    } catch (e: unknown) {
      error = String(e);
    }
  }

  async function doLogout() {
    await invoke("logout");
    authenticated = false;
    usage = null;
    history = [];
    view = "auth";
    if (pollTimer) { clearInterval(pollTimer); pollTimer = null; }
  }

  // --- 設定 ---
  async function saveSettings() {
    await invoke("save_settings_cmd", { s: settings });
    startPolling();
    view = "main";
  }

  // --- 表示ユーティリティ ---
  function formatUpdated(ts: number): string {
    const diff = Math.floor(Date.now() / 1000) - ts;
    if (diff < 60)  return `${diff}秒前`;
    if (diff < 3600) return `${Math.floor(diff / 60)}分前`;
    return `${Math.floor(diff / 3600)}時間前`;
  }
</script>

<div class="app">

  <!-- ======== 認証画面 ======== -->
  {#if view === "auth"}
    <div class="panel auth-panel">
      <div class="logo-row">
        <span class="app-name">usagemon</span>
      </div>
      <p class="description">Claude の使用状況をモニターします。<br>Anthropic アカウントで認証してください。</p>

      {#if !authUrl}
        <button class="btn-primary" onclick={beginAuth}>
          ブラウザで認証する
        </button>
      {:else}
        <p class="hint">ブラウザで認証後、表示されたコードを貼り付けてください。</p>
        <input
          class="code-input"
          type="text"
          placeholder="認証コードを入力..."
          bind:value={authCode}
          onkeydown={(e) => e.key === "Enter" && submitCode()}
        />
        <button class="btn-primary" onclick={submitCode} disabled={!authCode}>
          確認
        </button>
        <button class="btn-link" onclick={beginAuth}>ブラウザを再度開く</button>
      {/if}

      {#if error}
        <p class="error">{error}</p>
      {/if}
    </div>

  <!-- ======== 設定画面 ======== -->
  {:else if view === "settings"}
    <div class="panel">
      <div class="panel-header">
        <button class="btn-icon" onclick={() => (view = "main")}>←</button>
        <span class="panel-title">設定</span>
      </div>

      <div class="setting-row">
        <label for="poll">ポーリング間隔</label>
        <select id="poll" bind:value={settings.poll_interval_min}>
          <option value={5}>5 分</option>
          <option value={15}>15 分</option>
          <option value={30}>30 分</option>
          <option value={60}>60 分</option>
        </select>
      </div>

      <div class="setting-row">
        <label for="boot">スタートアップ起動</label>
        <input id="boot" type="checkbox" bind:checked={settings.start_on_boot} />
      </div>

      <div class="setting-actions">
        <button class="btn-primary" onclick={saveSettings}>保存</button>
        <button class="btn-danger" onclick={doLogout}>ログアウト</button>
      </div>
    </div>

  <!-- ======== メイン画面 ======== -->
  {:else}
    <div class="panel">
      <div class="panel-header">
        <span class="app-name">usagemon</span>
        <div class="header-actions">
          {#if loading}
            <span class="spinner"></span>
          {:else}
            <button class="btn-icon" onclick={refresh} title="今すぐ更新">↻</button>
          {/if}
          <button class="btn-icon" onclick={() => (view = "settings")} title="設定">⚙</button>
        </div>
      </div>

      {#if error && usage}
        <p class="error-inline">{error}</p>
      {/if}

      {#if usage}
        <div class="usage-section">
          <UsageBar
            label="5 時間ウィンドウ"
            percent={usage.window_5h.percent}
            resetAt={usage.window_5h.reset_at}
          />
          <UsageBar
            label="7 日間ウィンドウ"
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
              <span class="label">追加使用料</span>
              <span class="amount">
                ${usage.extra.used_usd.toFixed(2)}
                {#if usage.extra.limit_usd}
                  / ${usage.extra.limit_usd.toFixed(2)}
                {/if}
              </span>
            </div>
          {/if}
        </div>

        <UsageChart data={history} />

        <div class="updated">
          更新: {formatUpdated(usage.fetched_at)}
        </div>
      {:else if error}
        <p class="error">{error}</p>
        <button class="btn-link" onclick={refresh}>再試行</button>
      {:else if loading}
        <p class="loading-text">読み込み中...</p>
      {/if}
    </div>
  {/if}

</div>

<style>
  :global(*, *::before, *::after) { box-sizing: border-box; margin: 0; padding: 0; }
  :global(body) {
    background: #111827;
    color: #f3f4f6;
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

  .panel-title { font-size: 14px; font-weight: 600; }

  .app-name {
    font-size: 15px;
    font-weight: 700;
    color: #e5e7eb;
    letter-spacing: -0.02em;
  }

  .header-actions { display: flex; gap: 4px; align-items: center; }

  .btn-icon {
    background: transparent;
    border: none;
    color: #6b7280;
    font-size: 16px;
    cursor: pointer;
    padding: 4px 6px;
    border-radius: 4px;
    transition: color 0.15s, background 0.15s;
  }
  .btn-icon:hover { color: #e5e7eb; background: #1f2937; }

  /* --- Usage セクション --- */
  .usage-section { margin-bottom: 4px; }

  .extra-usage {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 8px 0;
    border-top: 1px solid #1f2937;
    margin-top: 4px;
  }
  .extra-usage .label { font-size: 12px; color: #9ca3af; text-transform: uppercase; letter-spacing: 0.05em; }
  .extra-usage .amount { font-size: 14px; font-weight: 600; color: #60a5fa; font-variant-numeric: tabular-nums; }

  .updated { font-size: 11px; color: #4b5563; margin-top: 10px; text-align: right; }

  /* --- 認証画面 --- */
  .auth-panel { justify-content: center; align-items: center; text-align: center; gap: 12px; }
  .logo-row { margin-bottom: 4px; }
  .description { color: #9ca3af; font-size: 13px; line-height: 1.6; }
  .hint { color: #6b7280; font-size: 12px; }

  .code-input {
    width: 100%;
    padding: 8px 12px;
    background: #1f2937;
    border: 1px solid #374151;
    border-radius: 6px;
    color: #f3f4f6;
    font-size: 13px;
    outline: none;
    transition: border-color 0.15s;
  }
  .code-input:focus { border-color: #3b82f6; }

  /* --- 設定画面 --- */
  .setting-row {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 10px 0;
    border-bottom: 1px solid #1f2937;
  }
  .setting-row label { color: #d1d5db; font-size: 13px; }
  .setting-row select {
    background: #1f2937;
    border: 1px solid #374151;
    color: #f3f4f6;
    border-radius: 4px;
    padding: 4px 8px;
    font-size: 13px;
  }
  .setting-actions { display: flex; gap: 8px; margin-top: 16px; }

  /* --- ボタン --- */
  .btn-primary {
    padding: 8px 16px;
    background: #3b82f6;
    color: #fff;
    border: none;
    border-radius: 6px;
    font-size: 13px;
    font-weight: 500;
    cursor: pointer;
    transition: background 0.15s;
    width: 100%;
  }
  .btn-primary:hover:not(:disabled) { background: #2563eb; }
  .btn-primary:disabled { opacity: 0.5; cursor: not-allowed; }

  .btn-danger {
    padding: 8px 16px;
    background: #dc2626;
    color: #fff;
    border: none;
    border-radius: 6px;
    font-size: 13px;
    font-weight: 500;
    cursor: pointer;
    transition: background 0.15s;
    flex: 1;
  }
  .btn-danger:hover { background: #b91c1c; }

  .btn-link {
    background: transparent;
    border: none;
    color: #3b82f6;
    font-size: 12px;
    cursor: pointer;
    padding: 4px;
  }
  .btn-link:hover { text-decoration: underline; }

  /* --- その他 --- */
  .error { color: #f87171; font-size: 12px; margin-top: 8px; }
  .error-inline {
    color: #f87171;
    font-size: 11px;
    background: rgba(239,68,68,0.1);
    border: 1px solid rgba(239,68,68,0.3);
    border-radius: 4px;
    padding: 4px 8px;
    margin-bottom: 8px;
  }
  .loading-text { color: #6b7280; text-align: center; margin-top: 32px; }

  .spinner {
    display: inline-block;
    width: 14px;
    height: 14px;
    border: 2px solid #374151;
    border-top-color: #3b82f6;
    border-radius: 50%;
    animation: spin 0.7s linear infinite;
  }
  @keyframes spin { to { transform: rotate(360deg); } }
</style>
