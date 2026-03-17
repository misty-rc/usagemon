<script lang="ts">
  interface Props {
    label: string;
    percent: number;
    resetAt?: number | null;
  }

  let { label, percent, resetAt = null }: Props = $props();

  function barColor(p: number): string {
    if (p >= 80) return "var(--bar-high)";
    if (p >= 60) return "var(--bar-mid)";
    return "var(--bar-low)";
  }

  function formatReset(ts: number | null): string {
    if (!ts) return "";
    const diff = ts - Math.floor(Date.now() / 1000);
    if (diff <= 0) return "resetting soon";
    const h = Math.floor(diff / 3600);
    const m = Math.floor((diff % 3600) / 60);
    if (h > 0) return `resets in ${h}h ${m}m`;
    return `resets in ${m}m`;
  }
</script>

<div class="usage-bar">
  <div class="bar-header">
    <span class="label">{label}</span>
    <span class="percent" style="color: {barColor(percent)}">{percent.toFixed(1)}%</span>
  </div>
  <div class="bar-track">
    <div
      class="bar-fill"
      style="width: {Math.min(percent, 100)}%; background: {barColor(percent)}"
    ></div>
  </div>
  {#if resetAt}
    <div class="reset-time">{formatReset(resetAt)}</div>
  {/if}
</div>

<style>
  .usage-bar {
    margin-bottom: 12px;
  }

  .bar-header {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    margin-bottom: 4px;
  }

  .label {
    font-size: 12px;
    color: var(--text-muted);
    font-weight: 500;
    text-transform: uppercase;
  }

  .percent {
    font-size: 14px;
    font-weight: 700;
    font-variant-numeric: tabular-nums;
  }

  .bar-track {
    height: 8px;
    background: var(--border);
    border-radius: 4px;
    overflow: hidden;
  }

  .bar-fill {
    height: 100%;
    border-radius: 4px;
    transition: width 0.5s ease, background 0.3s ease;
  }

  .reset-time {
    font-size: 11px;
    color: var(--text-faint);
    margin-top: 3px;
  }
</style>
