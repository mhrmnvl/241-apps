<script setup lang="ts">
import { Moon, Star } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import { computed, ref } from 'vue'
import ToolCard from '@/shared/components/ToolCard.vue'
import { computerMove, winnerOf, type Board } from '../utils/threeInRow'

const emit = defineEmits<{ done: [] }>()

const PIECES = { player: 'bintangmu', computer: 'bulan' }
const emptyBoard = (): Board => Array.from({ length: 9 }, () => null)
const board = ref<Board>(emptyBoard())
const wins = ref(0)

const winner = computed(() => winnerOf(board.value))
const isOver = computed(
  () => winner.value !== null || !board.value.includes(null),
)
const message = computed(() => {
  if (winner.value === 'player') return 'Kamu menang!'
  if (winner.value === 'computer') return 'Bulan menang. Coba lagi.'
  return isOver.value ? 'Seri.' : 'Giliranmu. Kamu bintang.'
})

function place(index: number) {
  if (isOver.value || board.value[index]) return
  const next = [...board.value]
  next[index] = 'player'
  const answer = winnerOf(next) ? -1 : computerMove(next)
  if (answer >= 0) next[answer] = 'computer'
  board.value = next
  if (winner.value === 'player') wins.value += 1
  if (isOver.value) emit('done')
}
</script>

<template>
  <ToolCard title="Tiga sejajar">
    <p
      class="tool-lead"
      role="status"
    >
      {{ message }} Menang {{ wins }} kali.
    </p>
    <div class="row-board">
      <button
        v-for="(mark, index) in board"
        :key="index"
        type="button"
        class="row-place"
        :class="mark ? `row-place--${mark}` : ''"
        :aria-label="`Petak ${index + 1}, ${mark ? PIECES[mark] : 'kosong'}`"
        :aria-disabled="isOver || mark !== null"
        @click="place(index)"
      >
        <Star
          v-if="mark === 'player'"
          aria-hidden="true"
        />
        <Moon
          v-else-if="mark"
          aria-hidden="true"
        />
      </button>
    </div>
    <Button
      type="button"
      @click="board = emptyBoard()"
    >
      Mulai baru
    </Button>
  </ToolCard>
</template>
