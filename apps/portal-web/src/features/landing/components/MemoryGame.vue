<script setup lang="ts">
import { Bike, BookOpen, FlaskConical, Leaf, Moon, Palette } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import { computed, onBeforeUnmount, ref } from 'vue'
import ToolCard from '@/shared/components/ToolCard.vue'
import { createDeck } from '../utils/memoryDeck'

const PICTURES = [
  { name: 'Buku', icon: BookOpen },
  { name: 'Bulan', icon: Moon },
  { name: 'Labu', icon: FlaskConical },
  { name: 'Daun', icon: Leaf },
  { name: 'Sepeda', icon: Bike },
  { name: 'Palet', icon: Palette },
]
const symbols = PICTURES.map(({ name }) => name)

const deck = ref(createDeck(symbols))
const open = ref<number[]>([])
const found = ref<string[]>([])
const turns = ref(0)
let timer: ReturnType<typeof setTimeout> | undefined

const isDone = computed(() => found.value.length === symbols.length)

function isShown(id: number, symbol: string): boolean {
  return open.value.includes(id) || found.value.includes(symbol)
}

function flip(id: number, symbol: string) {
  if (open.value.length === 2 || isShown(id, symbol)) return
  open.value = [...open.value, id]
  if (open.value.length < 2) return
  turns.value += 1
  const first = deck.value.find((card) => card.id === open.value[0])
  if (first?.symbol === symbol) {
    found.value = [...found.value, symbol]
    open.value = []
    return
  }
  timer = setTimeout(() => {
    open.value = []
  }, 900)
}

function restart() {
  clearTimeout(timer)
  deck.value = createDeck(symbols)
  open.value = []
  found.value = []
  turns.value = 0
}

onBeforeUnmount(() => clearTimeout(timer))
</script>

<template>
  <ToolCard title="Cari pasangan">
    <p
      class="game-state"
      role="status"
    >
      <template v-if="isDone">Selesai dalam {{ turns }} giliran.</template>
      <template v-else>
        {{ found.length }} dari {{ symbols.length }} pasang, {{ turns }} giliran
      </template>
    </p>
    <ul class="memory-grid">
      <li
        v-for="(card, index) in deck"
        :key="card.id"
      >
        <button
          type="button"
          class="memory-card"
          :class="{
            'memory-card--open': isShown(card.id, card.symbol),
            'memory-card--found': found.includes(card.symbol),
          }"
          :aria-label="
            isShown(card.id, card.symbol)
              ? `Kartu ${index + 1}, ${card.symbol}`
              : `Kartu ${index + 1}, tertutup`
          "
          @click="flip(card.id, card.symbol)"
        >
          <component
            :is="PICTURES.find(({ name }) => name === card.symbol)?.icon"
            v-if="isShown(card.id, card.symbol)"
            aria-hidden="true"
          />
        </button>
      </li>
    </ul>
    <Button
      type="button"
      @click="restart"
    >
      Kocok ulang
    </Button>
  </ToolCard>
</template>
