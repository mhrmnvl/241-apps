<script setup lang="ts">
import { revealTab } from '../utils/revealTab'
import { ServiceUnavailable } from '@mts241alikhlash/ui'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import {
  Tabs,
  TabsContent,
  TabsList,
  TabsTrigger,
} from '@mts241alikhlash/ui/tabs'
import { toRef } from 'vue'
import { useCurriculumFilter } from '../composables/useCurriculumFilter'
import type { SchoolAcademicSnapshot } from '../types'
import SearchField from '@/shared/components/SearchField.vue'
import CurriculumSubjectList from './CurriculumSubjectList.vue'

const props = withDefaults(
  defineProps<{
    academic?: SchoolAcademicSnapshot | null
    loading: boolean
    error: boolean
  }>(),
  {
    academic: null,
  },
)

const emit = defineEmits<{
  retry: []
}>()

const {
  keyword,
  activeTabId,
  tabs,
  selectTab,
  activeGrade,
  filteredSubjectGroups,
  filteredExtracurriculars,
  hasData,
} = useCurriculumFilter(toRef(props, 'academic'))
</script>

<template>
  <section
    id="kurikulum"
    class="curriculum-section"
    aria-labelledby="curriculum-heading"
  >
    <div class="curriculum-inner">
      <div>
        <h2
          id="curriculum-heading"
          class="landing-heading"
        >
          Yang dipelajari di tiap kelas
        </h2>
        <p
          v-if="academic?.classrooms.length"
          class="curriculum-meta"
        >
          Rombongan belajar aktif: {{ academic.classrooms.join(', ') }}
        </p>
      </div>

      <div
        v-if="loading"
        role="status"
        class="curriculum-state marker-panel marker-panel--paper marker-frame"
      >
        <p class="state-title">Memuat struktur kurikulum madrasah...</p>
        <div class="skeleton-grid">
          <Skeleton
            v-for="bar in 3"
            :key="bar"
            class="h-18"
          />
        </div>
      </div>

      <ServiceUnavailable
        v-else-if="error"
        subject="Kurikulum"
        message="Periksa koneksi internet, lalu coba lagi."
        :retry="() => emit('retry')"
      />

      <div
        v-else-if="!hasData"
        class="curriculum-state marker-panel marker-panel--paper marker-frame"
      >
        <p class="state-title">
          Data kurikulum belum tersedia untuk tahun ajaran berjalan.
        </p>
        <p class="state-subtitle">
          Informasi mata pelajaran dan ekstrakurikuler akan muncul otomatis
          setelah disinkronkan oleh layanan akademik.
        </p>
      </div>

      <Tabs
        v-else
        class="curriculum-explorer"
        :model-value="activeTabId"
        @update:model-value="selectTab(String($event))"
      >
        <div class="explorer-toolbar">
          <TabsList
            class="marker-tabs marker-tabs--gold"
            aria-label="Tingkat kelas dan ekstrakurikuler"
            @click="revealTab"
            @focusin="revealTab"
          >
            <TabsTrigger
              v-for="tab in tabs"
              :key="tab.id"
              class="marker-tab"
              :value="tab.id"
            >
              {{ tab.label }}
            </TabsTrigger>
          </TabsList>

          <div class="w-full sm:w-80">
            <SearchField
              v-model="keyword"
              label="Cari mapel atau ekskul"
              placeholder="Misalnya fikih"
            />
          </div>
        </div>

        <TabsContent
          :value="activeTabId"
          class="curriculum-notebook marker-panel marker-panel--paper marker-frame"
        >
          <CurriculumSubjectList
            :is-extracurricular-tab="activeTabId === 'ekstrakurikuler'"
            :active-grade="activeGrade"
            :filtered-subject-groups="filteredSubjectGroups"
            :filtered-extracurriculars="filteredExtracurriculars"
            :keyword="keyword"
          />
        </TabsContent>
      </Tabs>
    </div>
  </section>
</template>
