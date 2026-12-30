<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { Checkbox } from '@mts241alikhlash/ui/checkbox'
import { computed, ref, watch } from 'vue'
import ToolCard from '@/shared/components/ToolCard.vue'
import { readSavedList, saveList } from '@/shared/utils/savedList'
import { toggled } from '@/shared/utils/toggled'
import { ADMISSION_STEPS, SAMPLE_DOCUMENTS } from '../data/sampleAdmission'
import { ADMISSION_URL } from '../utils/publicLinks'
import LandingSectionHead from './LandingSectionHead.vue'

const STORAGE_KEY = 'portal-admission-documents'
const ready = ref(readSaved())
const readyCount = computed(() => ready.value.length)
const isComplete = computed(() => readyCount.value === SAMPLE_DOCUMENTS.length)

function readSaved(): string[] {
  const saved = readSavedList(STORAGE_KEY)
  return SAMPLE_DOCUMENTS.map(({ id }) => id).filter((id) => saved.includes(id))
}

watch(ready, (ids) => saveList(STORAGE_KEY, ids))
</script>

<template>
  <section
    id="ppdb"
    class="admission-section"
    aria-labelledby="admission-heading"
  >
    <LandingSectionHead
      id="admission-heading"
      title="Lima langkah jadi siswa baru"
      lead="Semua langkahnya bisa diselesaikan dari rumah."
    />
    <div class="admission-layout">
      <ol class="admission-steps">
        <li
          v-for="(step, index) in ADMISSION_STEPS"
          :key="step.title"
          class="admission-step"
        >
          <span
            class="admission-number"
            aria-hidden="true"
            >{{ index + 1 }}</span
          >
          <h3 class="admission-title">{{ step.title }}</h3>
          <p>{{ step.text }}</p>
        </li>
      </ol>

      <ToolCard
        title="Cek kesiapan berkasmu"
        class="admission-documents"
      >
        <p class="section-lead">
          Daftar ini contoh. Persyaratan resminya ada di situs PPDB.
        </p>
        <p
          class="checklist-count"
          role="status"
        >
          {{
            isComplete
              ? 'Semua berkas siap. Tinggal mendaftar.'
              : `${readyCount} dari ${SAMPLE_DOCUMENTS.length} berkas siap`
          }}
        </p>
        <div>
          <label
            v-for="document in SAMPLE_DOCUMENTS"
            :key="document.id"
            class="checklist-item"
          >
            <Checkbox
              :model-value="ready.includes(document.id)"
              @update:model-value="ready = toggled(ready, document.id)"
            />
            <span>{{ document.name }}</span>
          </label>
        </div>
        <div class="admission-action">
          <Button
            as="a"
            :href="ADMISSION_URL"
            target="_blank"
            rel="noopener noreferrer"
          >
            Buka situs PPDB
          </Button>
          <p
            class="marker-note admission-note"
            aria-hidden="true"
          >
            dari rumah
          </p>
        </div>
      </ToolCard>
    </div>
  </section>
</template>
