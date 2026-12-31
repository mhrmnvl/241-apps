<script setup lang="ts">
import ChoiceArrow from '@/shared/components/ChoiceArrow.vue'
import RowHints from '@/shared/components/RowHints.vue'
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
import PartUnavailable from '@/shared/components/PartUnavailable.vue'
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
      <h2
        id="curriculum-heading"
        class="landing-heading"
      >
        Mata pelajaran tiap kelas
      </h2>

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

      <PartUnavailable
        v-else-if="error"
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
          Mata pelajaran dan ekstrakurikuler akan tampil di sini setelah
          ditetapkan madrasah.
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
            class="marker-tabs sliding-row marker-tabs--gold"
            aria-label="Tingkat kelas dan ekstrakurikuler"
          >
            <TabsTrigger
              v-for="tab in tabs"
              :key="tab.id"
              class="marker-tab"
              :value="tab.id"
            >
              {{ tab.label }}
            </TabsTrigger>
            <RowHints />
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
    <ChoiceArrow
      :choice="activeTabId"
      from=".marker-tab[data-state='active']"
      to=".curriculum-notebook"
    />
  </section>
</template>
