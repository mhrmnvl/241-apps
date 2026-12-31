<script setup lang="ts">
import { Checkbox } from '@mts241alikhlash/ui/checkbox'
import { computed, ref, watch } from 'vue'
import ToolCard from '@/shared/components/ToolCard.vue'
import {
  packText,
  readSavedList,
  saveList,
  unpackText,
} from '@/shared/utils/savedList'
import { toggled } from '@/shared/utils/toggled'
import type { AdmissionDocument } from '../types'

const STORAGE_KEY = 'portal-admission-documents'
const NOTES = {
  REQUIRED: '',
  LATER: ' (bisa menyusul)',
  OPTIONAL: ' (tidak wajib)',
}

const props = defineProps<{
  documents: AdmissionDocument[]
  hasSeats: boolean
}>()

const ready = ref(readSavedList(STORAGE_KEY).map(unpackText))
const required = computed(() =>
  props.documents.filter(({ requirement }) => requirement === 'REQUIRED'),
)
const progress = computed(() => {
  const count = required.value.length
  const done = required.value.filter(({ name }) =>
    ready.value.includes(name),
  ).length
  if (done < count) return `${done} dari ${count} berkas wajib siap`
  const status = count
    ? 'Semua berkas wajib siap.'
    : 'Tidak ada berkas wajib untuk mendaftar.'
  return props.hasSeats ? `${status} Silakan mendaftar.` : status
})

watch(ready, (names) => saveList(STORAGE_KEY, names.map(packText)))
</script>

<template>
  <ToolCard
    title="Persyaratan"
    class="admission-card"
  >
    <p class="section-lead">Centang berkas yang sudah Anda siapkan.</p>
    <p
      class="checklist-count"
      role="status"
    >
      {{ progress }}
    </p>
    <div class="admission-documents">
      <label
        v-for="(document, place) in documents"
        :key="place"
        class="checklist-item"
      >
        <Checkbox
          :model-value="ready.includes(document.name)"
          @update:model-value="ready = toggled(ready, document.name)"
        />
        <span>{{ document.name }}{{ NOTES[document.requirement] }}</span>
      </label>
    </div>
  </ToolCard>
</template>
