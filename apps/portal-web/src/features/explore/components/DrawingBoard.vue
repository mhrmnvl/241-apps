<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { ref } from 'vue'
import { PAINTS } from '../data/coloring'
import { saveDrawing } from '../utils/saveDrawing'
import { strokePath, type Point } from '../utils/strokePath'

interface Stroke {
  points: Point[]
  color: string
  width: number
}

const emit = defineEmits<{ done: [] }>()

const WIDTHS = [
  { label: 'Tipis', width: 6 },
  { label: 'Sedang', width: 16 },
  { label: 'Tebal', width: 40 },
]
const boardRef = ref<SVGSVGElement | null>(null)
const strokes = ref<Stroke[]>([])
const color = ref(PAINTS[0]?.color ?? '')
const width = ref(16)
const isDrawing = ref(false)
const notice = ref('')

function pointAt({ clientX, clientY }: PointerEvent): Point {
  const board = boardRef.value
  if (!board) return { x: 0, y: 0 }
  const box = board.getBoundingClientRect()
  const { width: boardWidth } = board.viewBox.baseVal
  const scale = boardWidth / box.width
  return {
    x: Math.round((clientX - box.left) * scale),
    y: Math.round((clientY - box.top) * scale),
  }
}

function begin(event: PointerEvent) {
  boardRef.value?.setPointerCapture(event.pointerId)
  isDrawing.value = true
  strokes.value.push({
    points: [pointAt(event)],
    color: color.value,
    width: width.value,
  })
}

function draw(event: PointerEvent) {
  if (isDrawing.value) strokes.value.at(-1)?.points.push(pointAt(event))
}

async function save() {
  if (!boardRef.value) return
  try {
    await saveDrawing(boardRef.value, 'gambarku-241.png')
    notice.value = 'Gambar tersimpan di perangkatmu.'
    emit('done')
  } catch {
    notice.value = 'Gambar belum bisa disimpan dari browser ini.'
  }
}
</script>

<template>
  <article
    class="board"
    aria-labelledby="board-title"
  >
    <h3
      id="board-title"
      class="tool-title"
    >
      Papan gambar
    </h3>
    <svg
      ref="boardRef"
      viewBox="0 0 1200 700"
      class="board-paper"
      role="img"
      :aria-label="`Papan gambar, ${strokes.length} goresan`"
      @pointerdown.prevent="begin"
      @pointermove="draw"
      @pointerup="isDrawing = false"
      @pointercancel="isDrawing = false"
    >
      <rect
        width="1200"
        height="700"
        fill="#ffffff"
      />
      <path
        v-for="(stroke, index) in strokes"
        :key="index"
        :d="strokePath(stroke.points)"
        :stroke="stroke.color"
        :stroke-width="stroke.width"
        fill="none"
        stroke-linecap="round"
        stroke-linejoin="round"
      />
    </svg>
    <div class="board-tools">
      <div class="paints">
        <button
          v-for="item in PAINTS"
          :key="item.name"
          type="button"
          class="paint"
          :style="{ '--button-face': item.color }"
          :aria-label="item.name"
          :aria-pressed="item.color === color"
          @click="color = item.color"
        />
      </div>
      <div class="explorer-tabs">
        <Button
          v-for="item in WIDTHS"
          :key="item.label"
          :variant="item.width === width ? 'default' : 'outline'"
          type="button"
          :aria-pressed="item.width === width"
          @click="width = item.width"
        >
          {{ item.label }}
        </Button>
      </div>
      <div class="tool-actions">
        <Button
          type="button"
          :disabled="strokes.length === 0"
          @click="save"
        >
          Simpan gambarku
        </Button>
        <Button
          variant="outline"
          type="button"
          :disabled="strokes.length === 0"
          @click="strokes.pop()"
        >
          Urungkan
        </Button>
        <Button
          variant="outline"
          type="button"
          :disabled="strokes.length === 0"
          @click="strokes = []"
        >
          Hapus semua
        </Button>
      </div>
    </div>
    <p
      class="tool-note"
      role="status"
    >
      {{ notice }}
    </p>
  </article>
</template>
