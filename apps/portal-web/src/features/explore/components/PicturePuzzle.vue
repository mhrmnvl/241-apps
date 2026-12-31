<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { computed, ref } from 'vue'
import pictureUrl from '@/features/landing/assets/campus.svg'
import ToolCard from '@/shared/components/ToolCard.vue'
import {
  canMove,
  isSolved,
  moveTile,
  shuffleTiles,
} from '../utils/slidingPuzzle'

const emit = defineEmits<{ done: [] }>()

const EMPTY = 8
const tiles = ref(shuffleTiles())
const moves = ref(0)
const isDone = computed(() => isSolved(tiles.value))

function pictureOf(tile: number) {
  return {
    backgroundImage: `url('${pictureUrl}')`,
    backgroundPosition: `${(tile % 3) * 50}% ${Math.floor(tile / 3) * 50}%`,
  }
}

function move(index: number) {
  if (isDone.value || !canMove(tiles.value, index)) return
  tiles.value = moveTile(tiles.value, index)
  moves.value += 1
  if (isDone.value) emit('done')
}

function restart() {
  tiles.value = shuffleTiles()
  moves.value = 0
}
</script>

<template>
  <ToolCard
    title="Geser gambar"
    class="tool--tall"
  >
    <p
      class="tool-lead"
      role="status"
    >
      <template v-if="isDone">Rapi dalam {{ moves }} geseran.</template>
      <template v-else>
        Ketuk kepingan di sebelah tempat kosong. {{ moves }} geseran.
      </template>
    </p>
    <div class="puzzle">
      <button
        v-for="(tile, index) in tiles"
        :key="tile"
        type="button"
        class="puzzle-tile"
        :class="{ 'puzzle-tile--empty': tile === EMPTY && !isDone }"
        :style="tile === EMPTY && !isDone ? undefined : pictureOf(tile)"
        :aria-label="
          tile === EMPTY && !isDone ? 'Tempat kosong' : `Kepingan ${tile + 1}`
        "
        :aria-disabled="!canMove(tiles, index)"
        @click="move(index)"
      >
        <span v-if="!isDone && tile !== EMPTY">{{ tile + 1 }}</span>
      </button>
    </div>
    <Button
      type="button"
      @click="restart"
    >
      Acak ulang
    </Button>
  </ToolCard>
</template>
