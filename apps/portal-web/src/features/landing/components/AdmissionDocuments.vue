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
const GROUPS = [
  { requirement: 'REQUIRED', title: 'Berkas wajib' },
  { requirement: 'LATER', title: 'Berkas yang bisa menyusul' },
  { requirement: 'OPTIONAL', title: 'Berkas pendukung' },
] as const

const props = defineProps<{
  documents: AdmissionDocument[]
  hasSeats: boolean
}>()

const ready = ref(readSavedList(STORAGE_KEY).map(unpackText))
const groups = computed(() =>
  GROUPS.map(({ requirement, title }) => ({
    title,
    documents: props.documents.filter(
      (document) => document.requirement === requirement,
    ),
  })),
)
const progress = computed(() => {
  const required = groups.value[0]?.documents ?? []
  const count = required.length
  const done = required.filter(({ name }) => ready.value.includes(name)).length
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
    <template
      v-for="group in groups"
      :key="group.title"
    >
      <div
        v-if="group.documents.length"
        class="admission-documents"
        role="group"
        :aria-label="group.title"
      >
        <h4 class="documents-title">{{ group.title }}</h4>
        <label
          v-for="(document, place) in group.documents"
          :key="place"
          class="checklist-item"
        >
          <Checkbox
            :model-value="ready.includes(document.name)"
            @update:model-value="ready = toggled(ready, document.name)"
          />
          <span>{{ document.name }}</span>
        </label>
      </div>
    </template>
  </ToolCard>
</template>
