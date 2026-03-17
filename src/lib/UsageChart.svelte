<script lang="ts">
  import { onMount, onDestroy } from "svelte";
  import type { Chart as ChartType } from "chart.js";

  interface HistoryPoint {
    timestamp: number;
    pct_5h: number;
    pct_7d: number;
  }

  interface Props {
    data: HistoryPoint[];
    theme?: string;
  }

  let { data, theme = "default" }: Props = $props();

  let canvas: HTMLCanvasElement;
  let chart: ChartType | null = null;

  type DurationKey = "1h" | "24h" | "7d" | "30d";
  let duration: DurationKey = $state("24h");

  const durations: { key: DurationKey; label: string; secs: number }[] = [
    { key: "1h",  label: "1h",  secs: 3600 },
    { key: "24h", label: "24h", secs: 86400 },
    { key: "7d",  label: "7d",  secs: 604800 },
    { key: "30d", label: "30d", secs: 2592000 },
  ];

  function themeColors(t: string) {
    if (t === "eva") return {
      color5h:   "#ff9900",
      color7d:   "#ff4400",
      fill5h:    "rgba(255,153,0,0.1)",
      fill7d:    "rgba(255,68,0,0.1)",
      tick:      "#885500",
      grid:      "#1a0e00",
      legend:    "#cc7700",
    };
    return {
      color5h:   "#3b82f6",
      color7d:   "#a855f7",
      fill5h:    "rgba(59,130,246,0.08)",
      fill7d:    "rgba(168,85,247,0.08)",
      tick:      "#6b7280",
      grid:      "#1f2937",
      legend:    "#9ca3af",
    };
  }

  function filteredData() {
    const sel = durations.find((d) => d.key === duration)!;
    const cutoff = Math.floor(Date.now() / 1000) - sel.secs;
    return data.filter((p) => p.timestamp >= cutoff);
  }

  function buildChartData() {
    const pts = filteredData();
    const c = themeColors(theme);
    return {
      labels: pts.map((p) =>
        new Date(p.timestamp * 1000).toLocaleString("ja-JP", {
          month: "numeric", day: "numeric",
          hour: "2-digit", minute: "2-digit",
        })
      ),
      datasets: [
        {
          label: "5h",
          data: pts.map((p) => p.pct_5h),
          borderColor: c.color5h,
          backgroundColor: c.fill5h,
          tension: 0.3,
          pointRadius: 2,
          fill: true,
        },
        {
          label: "7d",
          data: pts.map((p) => p.pct_7d),
          borderColor: c.color7d,
          backgroundColor: c.fill7d,
          tension: 0.3,
          pointRadius: 2,
          fill: true,
        },
      ],
    };
  }

  async function initChart() {
    const { Chart, registerables } = await import("chart.js");
    Chart.register(...registerables);
    const c = themeColors(theme);

    chart = new Chart(canvas, {
      type: "line",
      data: buildChartData(),
      options: {
        responsive: true,
        maintainAspectRatio: false,
        animation: { duration: 300 },
        scales: {
          x: {
            ticks: { color: c.tick, maxTicksLimit: 5, maxRotation: 0, font: { size: 10 } },
            grid: { color: c.grid },
          },
          y: {
            min: 0,
            max: 100,
            ticks: { color: c.tick, font: { size: 10 }, callback: (v) => `${v}%` },
            grid: { color: c.grid },
          },
        },
        plugins: {
          legend: { labels: { color: c.legend, font: { size: 11 }, boxWidth: 12 } },
          tooltip: {
            callbacks: {
              label: (ctx) => ` ${ctx.dataset.label}: ${(ctx.raw as number).toFixed(1)}%`,
            },
          },
        },
      },
    });
  }

  function updateChart() {
    if (!chart) return;
    const d = buildChartData();
    const c = themeColors(theme);
    chart.data.labels = d.labels;
    chart.data.datasets[0].data = d.datasets[0].data;
    chart.data.datasets[0].borderColor = c.color5h;
    chart.data.datasets[0].backgroundColor = c.fill5h;
    chart.data.datasets[1].data = d.datasets[1].data;
    chart.data.datasets[1].borderColor = c.color7d;
    chart.data.datasets[1].backgroundColor = c.fill7d;
    if (chart.options.scales?.x?.ticks) (chart.options.scales.x.ticks as any).color = c.tick;
    if (chart.options.scales?.x?.grid)  (chart.options.scales.x.grid  as any).color = c.grid;
    if (chart.options.scales?.y?.ticks) (chart.options.scales.y.ticks as any).color = c.tick;
    if (chart.options.scales?.y?.grid)  (chart.options.scales.y.grid  as any).color = c.grid;
    if (chart.options.plugins?.legend?.labels) (chart.options.plugins.legend.labels as any).color = c.legend;
    chart.update();
  }

  onMount(initChart);
  onDestroy(() => chart?.destroy());

  $effect(() => {
    void data;
    void duration;
    void theme;
    updateChart();
  });
</script>

<div class="chart-wrapper">
  <div class="duration-tabs">
    {#each durations as d}
      <button
        class="tab"
        class:active={duration === d.key}
        onclick={() => (duration = d.key)}
      >{d.label}</button>
    {/each}
  </div>
  <div class="canvas-area">
    <canvas bind:this={canvas}></canvas>
  </div>
</div>

<style>
  .chart-wrapper {
    margin-top: 16px;
  }

  .duration-tabs {
    display: flex;
    gap: 4px;
    margin-bottom: 8px;
  }

  .tab {
    padding: 3px 10px;
    font-size: 11px;
    border: 1px solid var(--border);
    border-radius: 4px;
    background: transparent;
    color: var(--text-faint);
    cursor: pointer;
    transition: all 0.15s;
  }

  .tab:hover {
    color: var(--text-muted);
  }

  .tab.active {
    background: var(--accent);
    border-color: var(--accent);
    color: var(--accent-text, #fff);
  }

  .canvas-area {
    height: 140px;
    position: relative;
  }

  canvas {
    width: 100% !important;
    height: 100% !important;
  }
</style>
