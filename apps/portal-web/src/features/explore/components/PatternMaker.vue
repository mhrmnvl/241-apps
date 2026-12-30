<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { computed, ref } from 'vue'
import RangeField from '@/shared/components/RangeField.vue'
import { CARD_THEMES } from '../data/cardThemes'
import { saveDrawing } from '../utils/saveDrawing'
import ThemePicker from './ThemePicker.vue'

const emit = defineEmits<{ done: [] }>()

const drawingRef = ref<SVGSVGElement | null>(null)
const folds = ref(8)
const width = ref(70)
const depth = ref(150)
const themeName = ref(CARD_THEMES[0]?.name ?? '')
const notice = ref('')

const theme = computed(
  () =>
    CARD_THEMES.find(({ name }) => name === themeName.value) ?? CARD_THEMES[0],
)
const turns = computed(() =>
  Array.from(
    { length: folds.value },
    (_, index) => (360 / folds.value) * index,
  ),
)
const rings = computed(() => [
  { from: 300, to: 480, width: width.value * 1.3, color: theme.value?.band },
  { from: depth.value, to: 380, width: width.value, color: theme.value?.sun },
  { from: 40, to: 240, width: width.value * 0.7, color: theme.value?.field },
])

function petal(from: number, to: number, half: number): string {
  const middle = -(from + to) / 2
  return `M0 ${-from}L${half} ${middle}L0 ${-to}L${-half} ${middle}Z`
}

function surprise() {
  folds.value = 6 + Math.floor(Math.random() * 6) * 2
  width.value = 30 + Math.floor(Math.random() * 90)
  depth.value = 60 + Math.floor(Math.random() * 200)
}

async function save() {
  if (!drawingRef.value) return
  try {
    await saveDrawing(drawingRef.value, 'pola-241.png')
    notice.value = 'Pola tersimpan di perangkatmu.'
    emit('done')
  } catch {
    notice.value = 'Pola belum bisa disimpan dari browser ini.'
  }
}
</script>

<template>
  <article
    class="coloring"
    aria-labelledby="pattern-title"
  >
    <svg
      ref="drawingRef"
      viewBox="0 0 1000 1000"
      class="pattern-drawing"
      role="img"
      :aria-label="`Pola dengan ${folds} lipatan`"
    >
      <rect
        width="1000"
        height="1000"
        :fill="theme?.sky"
      />
      <g
        transform="translate(500 500)"
        stroke-linejoin="round"
        stroke-width="6"
        :stroke="theme?.ink"
      >
        <g
          v-for="(ring, layer) in rings"
          :key="layer"
        >
          <path
            v-for="turn in turns"
            :key="turn"
            :d="petal(ring.from, ring.to, ring.width)"
            :fill="ring.color"
            :transform="`rotate(${turn + (layer % 2) * (180 / folds)})`"
          />
        </g>
        <circle
          r="44"
          :fill="theme?.sun"
        />
      </g>
    </svg>
    <div class="coloring-side">
      <h3
        id="pattern-title"
        class="tool-title"
      >
        Rancang pola geometris
      </h3>
      <RangeField
        v-model="folds"
        :label="`${folds} lipatan`"
        :min="6"
        :max="16"
        :step="2"
      />
      <RangeField
        v-model="width"
        label="Lebar kelopak"
        :min="20"
        :max="140"
      />
      <RangeField
        v-model="depth"
        label="Jarak dari tengah"
        :min="40"
        :max="280"
      />
      <ThemePicker v-model="themeName" />
      <div class="tool-actions">
        <Button
          type="button"
          @click="save"
        >
          Simpan pola
        </Button>
        <Button
          variant="outline"
          type="button"
          @click="surprise"
        >
          Acak
        </Button>
      </div>
      <p
        class="tool-note"
        role="status"
      >
        {{ notice }}
      </p>
    </div>
  </article>
</template>
