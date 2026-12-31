<script setup lang="ts">
import { ArrowDown, ArrowLeft, ArrowRight, ArrowUp } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import { computed, ref } from 'vue'
import ToolCard from '@/shared/components/ToolCard.vue'
import { createMaze, isOpen, stepInMaze, type Direction } from '../utils/maze'

const emit = defineEmits<{ done: [] }>()

const SIZE = 9
const GOAL = SIZE * SIZE - 1
const KEYS: Record<string, Direction> = {
  ArrowUp: 'up',
  ArrowRight: 'right',
  ArrowDown: 'down',
  ArrowLeft: 'left',
}
const BUTTONS = [
  { direction: 'up' as const, label: 'Ke atas', icon: ArrowUp },
  { direction: 'left' as const, label: 'Ke kiri', icon: ArrowLeft },
  { direction: 'down' as const, label: 'Ke bawah', icon: ArrowDown },
  { direction: 'right' as const, label: 'Ke kanan', icon: ArrowRight },
]

const maze = ref(createMaze(SIZE))
const place = ref(0)
const steps = ref(0)
const isDone = computed(() => place.value === GOAL)
const walls = computed(() =>
  Array.from({ length: SIZE * SIZE }, (_, index) => {
    const x = index % SIZE
    const y = Math.floor(index / SIZE)
    const right =
      x < SIZE - 1 && !isOpen(maze.value, index, index + 1)
        ? `M${x + 1} ${y}v1`
        : ''
    const below =
      y < SIZE - 1 && !isOpen(maze.value, index, index + SIZE)
        ? `M${x} ${y + 1}h1`
        : ''
    return right + below
  }).join(''),
)

function walk(direction: Direction) {
  if (isDone.value) return
  const next = stepInMaze(maze.value, place.value, direction)
  if (next === place.value) return
  place.value = next
  steps.value += 1
  if (isDone.value) emit('done')
}

function pressKey(event: KeyboardEvent) {
  const direction = KEYS[event.key]
  if (!direction) return
  event.preventDefault()
  walk(direction)
}

function restart() {
  maze.value = createMaze(SIZE)
  place.value = 0
  steps.value = 0
}
</script>

<template>
  <ToolCard
    title="Jalan ke masjid"
    @keydown="pressKey"
  >
    <p
      class="tool-lead"
      role="status"
    >
      {{
        isDone
          ? `Sampai dalam ${steps} langkah!`
          : 'Bawa titik kuning ke pintu hijau.'
      }}
    </p>
    <div class="maze-layout">
      <svg
        viewBox="-0.1 -0.1 9.2 9.2"
        class="maze"
        role="img"
        :aria-label="`Labirin, kolom ${(place % SIZE) + 1} baris ${Math.floor(place / SIZE) + 1} dari ${SIZE}`"
      >
        <path
          d="M8.2 9V8.55A0.3 0.3 0 0 1 8.8 8.55V9Z"
          class="maze-goal"
        />
        <path
          :d="`M0 0H${SIZE}V${SIZE}H0Z${walls}`"
          class="maze-walls"
        />
        <circle
          :cx="(place % SIZE) + 0.5"
          :cy="Math.floor(place / SIZE) + 0.5"
          r="0.28"
          class="maze-walker"
        />
      </svg>
      <div class="maze-keys">
        <Button
          v-for="button in BUTTONS"
          :key="button.direction"
          type="button"
          variant="outline"
          size="icon"
          :class="`maze-key--${button.direction}`"
          :aria-label="button.label"
          @click="walk(button.direction)"
        >
          <component
            :is="button.icon"
            aria-hidden="true"
          />
        </Button>
      </div>
    </div>
    <Button
      type="button"
      @click="restart"
    >
      Labirin baru
    </Button>
  </ToolCard>
</template>
