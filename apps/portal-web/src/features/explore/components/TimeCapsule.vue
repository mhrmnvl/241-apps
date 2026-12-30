<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import { formatDate, todayWib } from '@mts241alikhlash/web-shared/utils/format'
import { computed, ref } from 'vue'
import { laterDay } from '@/shared/utils/dayMath'
import {
  packText,
  readSavedList,
  saveList,
  unpackText,
} from '@/shared/utils/savedList'

const emit = defineEmits<{ done: [] }>()

const STORAGE_KEY = 'portal-letter'
const WAITS = [
  { label: '1 bulan', months: 1 },
  { label: '6 bulan', months: 6 },
  { label: '1 tahun', months: 12 },
]

const today = todayWib()
const saved = ref(readSavedList(STORAGE_KEY))
const text = ref('')
const months = ref(6)
const isAsking = ref(false)

const openDay = computed(() => saved.value[0] ?? '')
const letter = computed(() => unpackText(saved.value[1] ?? ''))
const isOpen = computed(() => openDay.value !== '' && openDay.value <= today)

function seal() {
  const content = text.value.trim()
  if (!content) return
  saved.value = [laterDay(today, months.value), packText(content)]
  saveList(STORAGE_KEY, saved.value)
  text.value = ''
  emit('done')
}

function discard() {
  if (!isAsking.value) {
    isAsking.value = true
    return
  }
  saved.value = []
  saveList(STORAGE_KEY, [])
  isAsking.value = false
}
</script>

<template>
  <article
    class="capsule"
    aria-labelledby="capsule-title"
  >
    <div>
      <h3
        id="capsule-title"
        class="tool-title"
      >
        Surat untuk dirimu nanti
      </h3>
      <p class="tool-lead">
        Tersimpan di perangkat ini saja. Kalau data browser dihapus, suratnya
        ikut hilang.
      </p>
    </div>
    <div
      v-if="letter"
      class="capsule-paper"
    >
      <p
        v-if="isOpen"
        class="capsule-letter"
      >
        {{ letter }}
      </p>
      <p
        v-else
        class="capsule-sealed"
      >
        Tersegel sampai {{ formatDate(openDay, 'long') }}
      </p>
      <Button
        variant="outline"
        type="button"
        @click="discard"
      >
        {{ isAsking ? 'Ya, buang suratnya' : 'Buang surat' }}
      </Button>
    </div>
    <form
      v-else
      class="capsule-paper"
      @submit.prevent="seal"
    >
      <FloatingLabelField
        label="Isi surat"
        for="capsule-text"
        :floating="text !== ''"
        class="w-full"
      >
        <Textarea
          id="capsule-text"
          v-model="text"
          class="min-h-40"
          maxlength="1000"
          placeholder="Hai, aku menulis ini saat kelas..."
        />
      </FloatingLabelField>
      <div class="explorer-tabs">
        <Button
          v-for="wait in WAITS"
          :key="wait.months"
          :variant="wait.months === months ? 'default' : 'outline'"
          type="button"
          :aria-pressed="wait.months === months"
          @click="months = wait.months"
        >
          {{ wait.label }}
        </Button>
      </div>
      <Button
        type="submit"
        :disabled="!text.trim()"
      >
        Segel suratnya
      </Button>
    </form>
  </article>
</template>
