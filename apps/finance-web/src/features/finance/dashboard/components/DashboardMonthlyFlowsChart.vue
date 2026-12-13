<script setup lang="ts">
import { computed } from 'vue'
import { MONTH_NAMES } from '../../shared/config'
import { formatMonthLabel, formatRupiah } from '../../shared/format'
import type { DashboardMonthlyPoint } from '../../shared/types'

const props = defineProps<{
  monthlySeries: DashboardMonthlyPoint[]
}>()

const VIEW_WIDTH = 720
const VIEW_HEIGHT = 240
const PAD_LEFT = 58
const PAD_RIGHT = 16
const PAD_TOP = 16
const PAD_BOTTOM = 30
const PLOT_WIDTH = VIEW_WIDTH - PAD_LEFT - PAD_RIGHT
const PLOT_HEIGHT = VIEW_HEIGHT - PAD_TOP - PAD_BOTTOM

const maxValue = computed(() =>
  Math.max(
    1,
    ...props.monthlySeries.map((item) => Math.max(item.inflow, item.outflow)),
  ),
)

const yTicks = computed(() => {
  const steps = 4
  return Array.from({ length: steps + 1 }, (_, index) => {
    const ratio = index / steps
    const value = maxValue.value * ratio
    const y = PAD_TOP + PLOT_HEIGHT - PLOT_HEIGHT * ratio
    return { value, y, label: formatYTick(value) }
  })
})

const barGroups = computed(() => {
  const count = Math.max(1, props.monthlySeries.length)
  const slotWidth = PLOT_WIDTH / count
  const barWidth = Math.max(6, Math.min(22, slotWidth * 0.34))
  const gap = Math.max(2, Math.min(6, slotWidth * 0.08))

  return props.monthlySeries.map((point, index) => {
    const monthName = MONTH_NAMES[point.monthNumber - 1] ?? point.month
    const shortLabel = `${monthName.slice(0, 3)} ${String(point.year).slice(-2)}`
    const fullLabel = formatMonthLabel(point.year, point.monthNumber)
    const centerX = PAD_LEFT + slotWidth * (index + 0.5)
    const inflowHeight = Math.max(
      point.inflow > 0 ? 2 : 0,
      (point.inflow / maxValue.value) * PLOT_HEIGHT,
    )
    const outflowHeight = Math.max(
      point.outflow > 0 ? 2 : 0,
      (point.outflow / maxValue.value) * PLOT_HEIGHT,
    )
    return {
      key: point.month,
      shortLabel,
      fullLabel,
      centerX,
      barWidth,
      inflowX: centerX - barWidth - gap / 2,
      inflowY: PAD_TOP + PLOT_HEIGHT - inflowHeight,
      inflowHeight,
      inflowTitle: `${fullLabel} - Pemasukan: ${formatRupiah(point.inflow)}`,
      outflowX: centerX + gap / 2,
      outflowY: PAD_TOP + PLOT_HEIGHT - outflowHeight,
      outflowHeight,
      outflowTitle: `${fullLabel} - Pengeluaran: ${formatRupiah(point.outflow)}`,
    }
  })
})

function formatYTick(tick: number): string {
  const abs = Math.abs(tick)
  if (abs >= 1_000_000_000) {
    return `${(tick / 1_000_000_000).toLocaleString('id-ID', { maximumFractionDigits: 1 })} M`
  }
  if (abs >= 1_000_000) {
    return `${(tick / 1_000_000).toLocaleString('id-ID', { maximumFractionDigits: 1 })} jt`
  }
  if (abs >= 1_000) {
    return `${Math.round(tick / 1_000)} rb`
  }
  return String(Math.round(tick))
}
</script>

<template>
  <div
    class="border-b px-4 py-4"
    data-testid="monthly-cashflow-chart"
  >
    <div class="h-64 w-full">
      <svg
        :viewBox="`0 0 ${VIEW_WIDTH} ${VIEW_HEIGHT}`"
        preserveAspectRatio="xMidYMid meet"
        role="img"
        aria-label="Grafik arus kas bulanan Pemasukan vs Pengeluaran"
        class="h-full w-full overflow-visible"
      >
        <g
          v-for="tick in yTicks"
          :key="tick.y"
        >
          <line
            :x1="PAD_LEFT"
            :x2="VIEW_WIDTH - PAD_RIGHT"
            :y1="tick.y"
            :y2="tick.y"
            stroke="currentColor"
            class="text-border"
            stroke-dasharray="3 3"
          />
          <text
            :x="PAD_LEFT - 8"
            :y="tick.y + 4"
            text-anchor="end"
            class="fill-muted-foreground text-[11px] tabular-nums"
          >
            {{ tick.label }}
          </text>
        </g>

        <g
          v-for="group in barGroups"
          :key="group.key"
        >
          <rect
            :x="group.inflowX"
            :y="group.inflowY"
            :width="group.barWidth"
            :height="group.inflowHeight"
            rx="3"
            fill="var(--success)"
          >
            <title>{{ group.inflowTitle }}</title>
          </rect>
          <rect
            :x="group.outflowX"
            :y="group.outflowY"
            :width="group.barWidth"
            :height="group.outflowHeight"
            rx="3"
            fill="var(--destructive)"
          >
            <title>{{ group.outflowTitle }}</title>
          </rect>
          <text
            :x="group.centerX"
            :y="VIEW_HEIGHT - 8"
            text-anchor="middle"
            class="fill-muted-foreground text-[11px]"
          >
            {{ group.shortLabel }}
          </text>
        </g>
      </svg>
    </div>
  </div>
</template>
