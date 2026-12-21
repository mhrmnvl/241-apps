<script setup lang="ts">
import { computed } from 'vue'
import type { WheelSegment } from '../domain/types'

const props = defineProps<{
  segments: readonly WheelSegment[]
  rotationDeg: number
  spinning: boolean
  pointerFlick?: boolean
  disabled: boolean
}>()

const emit = defineEmits<{
  spin: []
}>()

const CX = 240
const CY = 240
const R = 204

function polarToCartesian(
  radius: number,
  deg: number,
): { x: number; y: number } {
  const rad = ((deg - 90) * Math.PI) / 180
  return {
    x: CX + radius * Math.cos(rad),
    y: CY + radius * Math.sin(rad),
  }
}

interface RenderedSlice {
  segment: WheelSegment
  path: string
  labelX: number
  labelY: number
  subX: number
  subY: number
  midDeg: number
}

const slices = computed<RenderedSlice[]>(() => {
  const count = props.segments.length
  const step = 360 / Math.max(1, count)
  return props.segments.map((segment, idx) => {
    const startDeg = idx * step
    const endDeg = startDeg + step
    const midDeg = startDeg + step / 2
    const p1 = polarToCartesian(R, startDeg)
    const p2 = polarToCartesian(R, endDeg)
    const largeArc = step > 180 ? 1 : 0
    const path = `M ${CX} ${CY} L ${p1.x.toFixed(2)} ${p1.y.toFixed(2)} A ${R} ${R} 0 ${largeArc} 1 ${p2.x.toFixed(2)} ${p2.y.toFixed(2)} Z`
    const labelPos = polarToCartesian(R * 0.65, midDeg)
    const subPos = polarToCartesian(R * 0.45, midDeg)
    return {
      segment,
      path,
      labelX: labelPos.x,
      labelY: labelPos.y,
      subX: subPos.x,
      subY: subPos.y,
      midDeg,
    }
  })
})

const rimBulbs = computed(() =>
  Array.from({ length: 16 }, (_, idx) => {
    const pos = polarToCartesian(224, idx * 22.5)
    return { x: pos.x, y: pos.y, gold: idx % 2 === 0 }
  }),
)
</script>

<template>
  <div
    class="relative flex aspect-square w-full max-w-[440px] items-center justify-center sm:max-w-[490px]"
    :class="spinning ? 'wheel-spinning' : ''"
  >
    <div
      aria-hidden="true"
      class="pointer-events-none absolute inset-6 rounded-full bg-indigo-500/25 blur-3xl"
    />

    <svg
      viewBox="0 0 480 480"
      class="relative z-10 h-full w-full drop-shadow-[0_18px_36px_rgba(0,0,0,0.65)]"
      role="img"
      aria-label="Roda Putar Soal 241 Games"
    >
      <defs>
        <linearGradient
          id="wheelRim"
          x1="0%"
          y1="0%"
          x2="100%"
          y2="100%"
        >
          <stop
            offset="0%"
            stop-color="#fde047"
          />
          <stop
            offset="50%"
            stop-color="#f59e0b"
          />
          <stop
            offset="100%"
            stop-color="#b45309"
          />
        </linearGradient>
        <radialGradient
          id="wheelSheen"
          cx="35%"
          cy="30%"
          r="70%"
        >
          <stop
            offset="0%"
            stop-color="rgba(255,255,255,0.28)"
          />
          <stop
            offset="65%"
            stop-color="rgba(255,255,255,0.03)"
          />
          <stop
            offset="100%"
            stop-color="rgba(0,0,0,0.28)"
          />
        </radialGradient>
      </defs>

      <circle
        :cx="CX"
        :cy="CY"
        r="236"
        fill="#0f172a"
        stroke="url(#wheelRim)"
        stroke-width="8"
      />

      <circle
        v-for="(bulb, idx) in rimBulbs"
        :key="idx"
        :cx="bulb.x"
        :cy="bulb.y"
        r="5.5"
        :fill="bulb.gold ? '#fde047' : '#e0f2fe'"
        :class="bulb.gold ? 'wheel-bulb-a' : 'wheel-bulb-b'"
      />

      <g :transform="`rotate(${rotationDeg} ${CX} ${CY})`">
        <g
          v-for="slice in slices"
          :key="slice.segment.id"
        >
          <path
            :d="slice.path"
            :fill="slice.segment.fill"
            stroke="#0f172a"
            stroke-width="3"
          />
          <text
            :x="slice.labelX"
            :y="slice.labelY"
            :transform="`rotate(${slice.midDeg} ${slice.labelX} ${slice.labelY})`"
            text-anchor="middle"
            dominant-baseline="central"
            fill="#ffffff"
            font-size="18"
            font-weight="800"
            class="font-game select-none"
          >
            {{ slice.segment.label }}
          </text>
          <text
            :x="slice.subX"
            :y="slice.subY"
            :transform="`rotate(${slice.midDeg} ${slice.subX} ${slice.subY})`"
            text-anchor="middle"
            dominant-baseline="central"
            fill="rgba(255,255,255,0.85)"
            font-size="11"
            font-weight="700"
            class="select-none"
          >
            {{ slice.segment.sublabel }}
          </text>
        </g>

        <circle
          :cx="CX"
          :cy="CY"
          :r="R"
          fill="url(#wheelSheen)"
          pointer-events="none"
        />
      </g>

      <g
        class="pointer-tick"
        :style="{ transform: pointerFlick ? 'rotate(-18deg)' : 'rotate(0deg)' }"
      >
        <polygon
          points="240,50 222,12 258,12"
          fill="url(#wheelRim)"
          stroke="#0f172a"
          stroke-width="3.5"
          stroke-linejoin="round"
        />
        <circle
          cx="240"
          cy="18"
          r="5"
          fill="#fffbeb"
        />
      </g>
    </svg>

    <button
      type="button"
      data-testid="wheel-center-spin-btn"
      :disabled="spinning || disabled"
      class="arcade-btn font-game absolute z-20 flex size-24 flex-col items-center justify-center rounded-full border-4 border-amber-200 bg-gradient-to-b from-amber-300 via-amber-400 to-orange-500 text-lg font-extrabold tracking-wide text-slate-950 shadow-2xl disabled:cursor-not-allowed disabled:opacity-60 sm:size-28 sm:text-xl"
      :class="!spinning && !disabled ? 'timer-urgent' : ''"
      @click="emit('spin')"
    >
      {{ spinning ? '...' : 'PUTAR!' }}
    </button>
  </div>
</template>
