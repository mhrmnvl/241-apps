<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { ref } from 'vue'
import {
  GATE_PATH,
  PAINT_REGIONS,
  PAINTS,
  WINDOW_SCALE,
  type PaintRegion,
} from '../data/coloring'
import { saveDrawing } from '../utils/saveDrawing'

const emit = defineEmits<{ done: [] }>()

const PAINTED_FOR_STAMP = 8
const BLANK = '#ffffff'
const drawingRef = ref<SVGSVGElement | null>(null)
const brush = ref(PAINTS[0])
const painted = ref<Record<string, string>>({})
const isFailed = ref(false)

function scaled(scale = 1): string {
  return `translate(240 330) scale(${scale}) translate(-240 -330)`
}

function paintName(id: string): string {
  return (
    PAINTS.find(({ color }) => color === painted.value[id])?.name ??
    'belum diwarnai'
  )
}

function paint({ id }: PaintRegion) {
  painted.value = { ...painted.value, [id]: brush.value?.color ?? BLANK }
  if (Object.keys(painted.value).length === PAINTED_FOR_STAMP) emit('done')
}

async function save() {
  if (!drawingRef.value) return
  try {
    await saveDrawing(drawingRef.value, 'gerbang-241.png')
    isFailed.value = false
  } catch {
    isFailed.value = true
  }
}
</script>

<template>
  <article
    class="coloring"
    aria-labelledby="coloring-title"
  >
    <svg
      ref="drawingRef"
      viewBox="0 0 480 640"
      class="coloring-drawing"
      stroke="#12264f"
      stroke-width="5"
      stroke-linejoin="round"
    >
      <defs>
        <clipPath id="coloring-window">
          <path
            :d="GATE_PATH"
            :transform="scaled(WINDOW_SCALE)"
          />
        </clipPath>
      </defs>
      <g
        v-for="region in PAINT_REGIONS"
        :key="region.id"
        :clip-path="region.inside ? 'url(#coloring-window)' : undefined"
      >
        <path
          :d="region.path"
          :transform="region.scale ? scaled(region.scale) : undefined"
          :fill="painted[region.id] ?? BLANK"
          class="coloring-region"
          role="button"
          tabindex="0"
          :aria-label="`${region.label}, ${paintName(region.id)}`"
          @click="paint(region)"
          @keydown.enter.prevent="paint(region)"
          @keydown.space.prevent="paint(region)"
        />
      </g>
      <path
        :d="GATE_PATH"
        :transform="scaled(WINDOW_SCALE)"
        fill="none"
        pointer-events="none"
      />
    </svg>
    <div class="coloring-side">
      <h3
        id="coloring-title"
        class="tool-title"
      >
        Warnai gerbangmu
      </h3>
      <p class="tool-lead">Pilih warna, lalu ketuk bagian gambarnya.</p>
      <div class="paints">
        <button
          v-for="item in PAINTS"
          :key="item.color"
          type="button"
          class="paint"
          :style="{ '--button-face': item.color }"
          :aria-label="item.name"
          :aria-pressed="item.color === brush?.color"
          @click="brush = item"
        />
      </div>
      <div class="tool-actions">
        <Button
          type="button"
          @click="save"
        >
          Simpan gambar
        </Button>
        <Button
          variant="outline"
          type="button"
          @click="painted = {}"
        >
          Ulangi dari kosong
        </Button>
      </div>
      <p
        v-if="isFailed"
        role="alert"
      >
        Gambar belum bisa disimpan dari browser ini.
      </p>
    </div>
  </article>
</template>
