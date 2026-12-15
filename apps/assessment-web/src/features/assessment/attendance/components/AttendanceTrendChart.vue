<script setup lang="ts">
import { computed, ref } from 'vue'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import type { AttendanceTrendPoint } from '../types'

const props = defineProps<{
  trendData: AttendanceTrendPoint[]
}>()

const WIDTH = 640
const HEIGHT = 240
const PAD = { top: 20, right: 24, bottom: 32, left: 48 }
const PLOT_W = WIDTH - PAD.left - PAD.right
const PLOT_H = HEIGHT - PAD.top - PAD.bottom
const Y_TICKS = [0, 25, 50, 75, 100]

const hoveredIndex = ref<number | null>(null)

const coords = computed(() => {
  const count = props.trendData.length
  return props.trendData.map((point, index) => {
    const x =
      count <= 1
        ? PAD.left + PLOT_W / 2
        : PAD.left + (index / (count - 1)) * PLOT_W
    const clamped = Math.min(100, Math.max(0, point.percentage))
    const y = PAD.top + PLOT_H - (clamped / 100) * PLOT_H
    return { x, y, point }
  })
})

const linePath = computed(() => {
  if (coords.value.length < 2) return ''
  return coords.value
    .map(
      (c, idx) =>
        `${idx === 0 ? 'M' : 'L'} ${c.x.toFixed(1)} ${c.y.toFixed(1)}`,
    )
    .join(' ')
})

const areaPath = computed(() => {
  if (coords.value.length < 2) return ''
  const first = coords.value[0]
  const last = coords.value[coords.value.length - 1]
  if (!first || !last) return ''
  const baseline = (PAD.top + PLOT_H).toFixed(1)
  return `${linePath.value} L ${last.x.toFixed(1)} ${baseline} L ${first.x.toFixed(1)} ${baseline} Z`
})

const activePoint = computed(() =>
  hoveredIndex.value === null
    ? null
    : (coords.value[hoveredIndex.value] ?? null),
)

const ariaLabel = computed(() => {
  const summary = props.trendData
    .map((p) => `${p.monthLabel} ${p.percentage}%`)
    .join(', ')
  return `Tren persentase kehadiran: ${summary}`
})

function yForTick(tick: number): number {
  return PAD.top + PLOT_H - (tick / 100) * PLOT_H
}
</script>

<template>
  <Card
    gap="none"
    class="shadow-none"
  >
    <CardHeader standard>
      <CardTitle size="md">Tren Persentase Kehadiran</CardTitle>
    </CardHeader>
    <CardContent
      variant="standard"
      class="space-y-3"
    >
      <p class="text-control text-muted-foreground">
        Perkembangan rata-rata tingkat kehadiran siswa per bulan sepanjang
        semester aktif.
      </p>

      <div
        v-if="trendData.length > 0"
        class="relative h-64 w-full"
      >
        <svg
          :viewBox="`0 0 ${WIDTH} ${HEIGHT}`"
          class="h-full w-full overflow-visible"
          role="img"
          :aria-label="ariaLabel"
          @mouseleave="hoveredIndex = null"
        >
          <g
            v-for="tick in Y_TICKS"
            :key="tick"
          >
            <line
              :x1="PAD.left"
              :x2="WIDTH - PAD.right"
              :y1="yForTick(tick)"
              :y2="yForTick(tick)"
              stroke="var(--border)"
              stroke-dasharray="2 3"
            />
            <text
              :x="PAD.left - 8"
              :y="yForTick(tick) + 4"
              text-anchor="end"
              fill="var(--muted-foreground)"
              font-size="11"
            >
              {{ tick }}%
            </text>
          </g>

          <path
            v-if="areaPath"
            data-testid="trend-area"
            :d="areaPath"
            fill="var(--chart-1)"
            fill-opacity="0.15"
          />
          <path
            v-if="linePath"
            data-testid="trend-line"
            :d="linePath"
            fill="none"
            stroke="var(--chart-1)"
            stroke-width="2"
          />

          <g
            v-for="(item, idx) in coords"
            :key="`${item.point.year}-${item.point.month}`"
          >
            <text
              :x="item.x"
              :y="HEIGHT - 8"
              text-anchor="middle"
              fill="var(--muted-foreground)"
              font-size="11"
            >
              {{ item.point.monthLabel }}
            </text>
            <circle
              data-testid="trend-point"
              :cx="item.x.toFixed(1)"
              :cy="item.y.toFixed(1)"
              :r="hoveredIndex === idx ? 6 : 4"
              fill="var(--chart-1)"
              stroke="var(--background)"
              stroke-width="2"
              tabindex="0"
              class="cursor-pointer outline-none"
              :aria-label="`${item.point.monthLabel}: ${item.point.percentage}%`"
              @mouseenter="hoveredIndex = idx"
              @focus="hoveredIndex = idx"
              @blur="hoveredIndex = null"
            />
          </g>
        </svg>

        <div
          v-if="activePoint"
          class="pointer-events-none absolute top-2 right-2 rounded-md border bg-popover px-3 py-1.5 text-control text-popover-foreground shadow-sm"
        >
          <p class="font-medium">{{ activePoint.point.monthLabel }}</p>
          <p class="text-muted-foreground">
            Persentase Kehadiran:
            <span class="font-medium text-foreground">
              {{ activePoint.point.percentage }}%
            </span>
          </p>
        </div>
      </div>

      <p
        v-else
        class="py-6 text-center text-control text-muted-foreground"
      >
        Belum ada data kehadiran pada semester ini untuk ditampilkan.
      </p>
    </CardContent>
  </Card>
</template>
