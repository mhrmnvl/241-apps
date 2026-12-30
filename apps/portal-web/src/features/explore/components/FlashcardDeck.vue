<script setup lang="ts">
import { X } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import { computed, ref } from 'vue'
import TextField from '@/shared/components/TextField.vue'
import ToolCard from '@/shared/components/ToolCard.vue'
import { readSavedList, saveList } from '@/shared/utils/savedList'
import { packCards, unpackCards, type Flashcard } from '../utils/flashcards'

const emit = defineEmits<{ done: [] }>()

const STORAGE_KEY = 'portal-flashcards'
const MOST_CARDS = 40
const CARDS_FOR_STAMP = 3
const cards = ref(unpackCards(readSavedList(STORAGE_KEY)))
const front = ref('')
const back = ref('')
const queue = ref<Flashcard[]>([])
const isFlipped = ref(false)
const notice = ref('')
const current = computed(() => queue.value[0])

function keep() {
  saveList(STORAGE_KEY, packCards(cards.value))
}

function add() {
  const card = { front: front.value.trim(), back: back.value.trim() }
  if (!card.front || !card.back || cards.value.length >= MOST_CARDS) return
  cards.value.push(card)
  front.value = ''
  back.value = ''
  notice.value = ''
  keep()
}

function remove(index: number) {
  cards.value.splice(index, 1)
  keep()
}

function start() {
  queue.value = [...cards.value]
  isFlipped.value = false
}

function answer(isKnown: boolean) {
  const [card, ...rest] = queue.value
  if (!card) return
  queue.value = isKnown ? rest : [...rest, card]
  isFlipped.value = false
  if (queue.value.length > 0) return
  notice.value = 'Semua kartu sudah hafal.'
  if (cards.value.length >= CARDS_FOR_STAMP) emit('done')
}
</script>

<template>
  <ToolCard title="Kartu kilat buatanmu">
    <template v-if="current">
      <button
        type="button"
        class="flash"
        :class="{ 'flash--back': isFlipped }"
        @click="isFlipped = !isFlipped"
      >
        {{ isFlipped ? current.back : current.front }}
      </button>
      <p class="tool-note">
        {{ queue.length }} kartu lagi. Sentuh kartunya untuk membalik.
      </p>
      <div class="tool-actions">
        <Button
          type="button"
          @click="answer(true)"
        >
          Sudah hafal
        </Button>
        <Button
          variant="outline"
          type="button"
          @click="answer(false)"
        >
          Ulang nanti
        </Button>
      </div>
    </template>
    <template v-else>
      <form
        class="flash-form"
        @submit.prevent="add"
      >
        <TextField
          v-model="front"
          label="Sisi depan"
          maxlength="80"
          autocomplete="off"
          placeholder="Misalnya ibu kota Jepang"
        />
        <TextField
          v-model="back"
          label="Sisi belakang"
          maxlength="80"
          autocomplete="off"
          placeholder="Misalnya Tokyo"
        />
        <Button
          type="submit"
          :disabled="cards.length >= MOST_CARDS"
        >
          Tambah kartu
        </Button>
      </form>
      <p
        class="tool-note"
        role="status"
      >
        {{ notice || 'Kartumu tersimpan di perangkat ini saja.' }}
      </p>
      <template v-if="cards.length > 0">
        <ul class="tasks flash-list">
          <li
            v-for="(card, index) in cards"
            :key="index"
          >
            <span>{{ card.front }}</span>
            <Button
              variant="ghost"
              size="icon"
              type="button"
              :aria-label="`Hapus kartu ${card.front}`"
              @click="remove(index)"
            >
              <X aria-hidden="true" />
            </Button>
          </li>
        </ul>
        <Button
          type="button"
          @click="start"
        >
          Latihan {{ cards.length }} kartu
        </Button>
      </template>
    </template>
  </ToolCard>
</template>
