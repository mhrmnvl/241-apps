<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { computed, ref } from 'vue'
import TextField from '@/shared/components/TextField.vue'
import ToolCard from '@/shared/components/ToolCard.vue'
import { arabicDigits } from '../utils/arabicDigits'

const emit = defineEmits<{ done: [] }>()

const DIGITS = ['0', '1', '2', '3', '4', '5', '6', '7', '8', '9']
const RIGHT_FOR_STAMP = 5
const number = ref('241')
const asked = ref(randomNumber())
const answer = ref('')
const right = ref(0)
const notice = ref('')

const written = computed(() => arabicDigits(number.value))

function randomNumber(): string {
  return String(100 + Math.floor(Math.random() * 900))
}

function check() {
  if (!answer.value) return
  if (answer.value !== asked.value) {
    notice.value = 'Belum tepat. Cocokkan dengan tabel di atas.'
    return
  }
  right.value += 1
  notice.value = `Benar! ${right.value} kali.`
  asked.value = randomNumber()
  answer.value = ''
  if (right.value === RIGHT_FOR_STAMP) emit('done')
}
</script>

<template>
  <ToolCard title="Angka Arab">
    <ol class="digit-table">
      <li
        v-for="digit in DIGITS"
        :key="digit"
        class="gate-chip"
      >
        <span lang="ar">{{ arabicDigits(digit) }}</span>
        {{ digit }}
      </li>
    </ol>
    <TextField
      v-model="number"
      label="Tulis angka apa saja"
      inputmode="numeric"
      maxlength="12"
      autocomplete="off"
    />
    <p>
      Tulisan Arabnya <span lang="ar">{{ written }}</span>
    </p>
    <form
      class="digit-quiz"
      @submit.prevent="check"
    >
      <p id="digit-question">
        Kalau ini berapa?
        <span
          lang="ar"
          class="digit-asked"
          >{{ arabicDigits(asked) }}</span
        >
      </p>
      <div class="task-form">
        <TextField
          v-model.trim="answer"
          label="Jawabanmu"
          inputmode="numeric"
          maxlength="3"
          autocomplete="off"
          aria-describedby="digit-question"
        />
        <Button type="submit"> Periksa </Button>
      </div>
    </form>
    <p
      class="tool-note"
      role="status"
    >
      {{ notice }}
    </p>
  </ToolCard>
</template>
