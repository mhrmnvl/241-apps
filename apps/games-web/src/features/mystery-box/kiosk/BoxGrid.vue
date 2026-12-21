<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import { Check, Sparkles, X } from '@lucide/vue'
import type { BoxCell } from '../domain/types'
import { computeBoxGridLayout, pickGiftTheme } from './grid-layout'

const props = defineProps<{
  boxes: BoxCell[]
}>()

const emit = defineEmits<{
  openBox: [boxNumber: number]
}>()

const stageRef = ref<HTMLElement | null>(null)
const stageSize = ref({ width: 1280, height: 640 })
let observer: ResizeObserver | null = null

onMounted(() => {
  const el = stageRef.value
  if (!el) return
  const sync = (w: number, h: number) => {
    if (w > 0 && h > 0) {
      stageSize.value = { width: w, height: h }
    }
  }
  sync(el.clientWidth, el.clientHeight)
  if (typeof ResizeObserver !== 'undefined') {
    observer = new ResizeObserver((entries) => {
      const rect = entries[0]?.contentRect
      if (rect) sync(rect.width, rect.height)
    })
    observer.observe(el)
  }
})

onBeforeUnmount(() => {
  observer?.disconnect()
  observer = null
})

const layout = computed(() =>
  computeBoxGridLayout(
    props.boxes.length,
    stageSize.value.width,
    stageSize.value.height,
  ),
)

const gridStyle = computed(() => ({
  gridTemplateColumns: `repeat(${layout.value.cols}, minmax(0, 1fr))`,
  gridTemplateRows: `repeat(${layout.value.rows}, minmax(0, 1fr))`,
  gap: `${layout.value.gap}px`,
}))

const tileRadiusClass = computed(() => {
  if (layout.value.cellSize >= 120) return 'rounded-3xl border-2'
  if (layout.value.cellSize >= 72) return 'rounded-2xl border'
  return 'rounded-xl border'
})

const artWrapperStyle = computed(() => ({
  width: `${layout.value.artPx}px`,
  height: `${layout.value.artPx}px`,
}))

const badgeStyle = computed(() => ({
  fontSize: `${layout.value.fontPx}px`,
  padding: `${layout.value.badgePadY}px ${layout.value.badgePadX}px`,
  minWidth: `${Math.round(layout.value.fontPx * 1.45)}px`,
}))

const outcomeBadgeStyle = computed(() => ({
  width: `${layout.value.iconPx}px`,
  height: `${layout.value.iconPx}px`,
}))

const outcomeIconStyle = computed(() => ({
  width: `${Math.round(layout.value.iconPx * 0.6)}px`,
  height: `${Math.round(layout.value.iconPx * 0.6)}px`,
}))

function giftTheme(number: number) {
  return pickGiftTheme(number, layout.value.cols)
}
</script>

<template>
  <div
    ref="stageRef"
    class="min-h-0 flex-1 px-4 pb-4 pt-1"
  >
    <section
      class="grid h-full w-full"
      :style="gridStyle"
    >
      <button
        v-for="box in boxes"
        :key="box.number"
        type="button"
        :data-testid="`box-${box.number}`"
        :aria-label="
          box.status === 'CLOSED'
            ? `Buka kotak hadiah nomor ${box.number}`
            : `Kotak hadiah nomor ${box.number} sudah dibuka`
        "
        :disabled="box.status === 'RESOLVED'"
        class="mystery-tile group flex h-full w-full min-h-0 min-w-0 items-center justify-center text-white disabled:cursor-not-allowed"
        :class="[
          tileRadiusClass,
          box.status === 'RESOLVED'
            ? 'border-slate-800/80 bg-slate-950/55 text-slate-400 shadow-inner'
            : giftTheme(box.number).card,
        ]"
        @click="emit('openBox', box.number)"
      >
        <template v-if="box.status === 'CLOSED'">
          <span
            v-if="layout.showGlow"
            aria-hidden="true"
            class="pointer-events-none absolute size-28 rounded-full opacity-70 blur-2xl transition-opacity duration-200 group-hover:opacity-100"
            :class="giftTheme(box.number).glow"
          />

          <div
            class="relative flex shrink-0 items-center justify-center"
            :class="boxes.length <= 36 ? 'gift-idle-bob' : ''"
            :style="{
              ...artWrapperStyle,
              animationDelay: `${(box.number % 5) * 280}ms`,
            }"
          >
            <img
              :src="giftTheme(box.number).image"
              alt=""
              aria-hidden="true"
              draggable="false"
              class="gift-box-art h-full w-full select-none object-contain drop-shadow-[0_8px_12px_rgba(0,0,0,0.55)]"
            />
            <span
              class="font-game pointer-events-none absolute top-[62%] left-1/2 flex -translate-x-1/2 -translate-y-1/2 items-center justify-center rounded-xl border font-bold leading-none tracking-tight tabular-nums shadow-[0_4px_12px_rgba(0,0,0,0.75)]"
              :class="giftTheme(box.number).badge"
              :style="badgeStyle"
            >
              {{ box.number }}
            </span>
          </div>

          <span
            v-if="layout.showHoverTag"
            class="pointer-events-none absolute bottom-2 right-2.5 rounded-full bg-white/10 px-2.5 py-0.5 text-[11px] font-bold uppercase tracking-wider text-white/90 opacity-0 transition-opacity duration-150 group-hover:opacity-100"
          >
            Buka
          </span>
        </template>

        <template v-else>
          <div
            class="relative flex shrink-0 items-center justify-center"
            :style="artWrapperStyle"
          >
            <img
              src="/game-art/gift-box-open.webp"
              alt=""
              aria-hidden="true"
              draggable="false"
              class="h-full w-full select-none object-contain opacity-50 saturate-75"
            />
            <div
              class="modal-pop absolute top-[58%] left-1/2 flex -translate-x-1/2 -translate-y-1/2 items-center justify-center rounded-xl border shadow-lg backdrop-blur-xs"
              :class="
                box.outcome === 'CORRECT'
                  ? 'border-emerald-400/70 bg-emerald-950/85 text-emerald-300'
                  : box.outcome === 'WRONG'
                    ? 'border-rose-400/70 bg-rose-950/85 text-rose-300'
                    : 'border-amber-300/70 bg-amber-950/85 text-amber-300'
              "
              :style="outcomeBadgeStyle"
            >
              <Check
                v-if="box.outcome === 'CORRECT'"
                :style="outcomeIconStyle"
              />
              <X
                v-else-if="box.outcome === 'WRONG'"
                :style="outcomeIconStyle"
              />
              <Sparkles
                v-else
                :style="outcomeIconStyle"
              />
            </div>
          </div>
          <span
            v-if="layout.showResolvedLabel"
            class="font-game absolute bottom-1.5 rounded-full bg-slate-900/80 px-2 py-0.5 text-[11px] font-bold text-slate-400"
          >
            #{{ box.number }}
          </span>
        </template>
      </button>
    </section>
  </div>
</template>
