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
  }

  let { data }: Props = $props();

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

  function filteredData() {
    const sel = durations.find((d) => d.key === duration)!;
    const cutoff = Math.floor(Date.now() / 1000) - sel.secs;
    return data.filter((p) => p.timestamp >= cutoff);
  }

  function buildChartData() {
    const pts = filteredData();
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
          borderColor: "#3b82f6",
          backgroundColor: "rgba(59,130,246,0.08)",
          tension: 0.3,
          pointRadius: 2,
          fill: true,
        },
        {
          label: "7d",
          data: pts.map((p) => p.pct_7d),
          borderColor: "#a855f7",
          backgroundColor: "rgba(168,85,247,0.08)",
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

    chart = new Chart(canvas, {
      type: "line",
      data: buildChartData(),
      options: {
        responsive: true,
        maintainAspectRatio: false,
        animation: { duration: 300 },
        scales: {
          x: {
            ticks: { color: "#6b7280", maxTicksLimit: 5, maxRotation: 0, font: { size: 10 } },
            grid: { color: "#1f2937" },
          },
          y: {
            min: 0,
            max: 100,
            ticks: { color: "#6b7280", font: { size: 10 }, callback: (v) => `${v}%` },
            grid: { color: "#1f2937" },
          },
        },
        plugins: {
          legend: { labels: { color: "#9ca3af", font: { size: 11 }, boxWidth: 12 } },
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
    chart.data.labels = d.labels;
    chart.data.datasets[0].data = d.datasets[0].data;
    chart.data.datasets[1].data = d.datasets[1].data;
    chart.update();
  }

  onMount(initChart);
  onDestroy(() => chart?.destroy());

  $effect(() => {
    // data や duration が変わったらチャートを更新
    void data;
    void duration;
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
    border: 1px solid #374151;
    border-radius: 4px;
    background: transparent;
    color: #6b7280;
    cursor: pointer;
    transition: all 0.15s;
  }

  .tab:hover {
    border-color: #4b5563;
    color: #9ca3af;
  }

  .tab.active {
    background: #3b82f6;
    border-color: #3b82f6;
    color: #fff;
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
