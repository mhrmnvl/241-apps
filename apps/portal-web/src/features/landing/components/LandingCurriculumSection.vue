<script setup lang="ts">
import { toRef } from 'vue'
import { useCurriculumFilter } from '../composables/useCurriculumFilter'
import type { SchoolAcademicSnapshot } from '../types'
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
      <div class="curriculum-head">
        <div>
          <p class="curriculum-kicker">
            {{
              academic?.primaryCurriculumName
                ? `Struktur ${academic.primaryCurriculumName}`
                : 'Struktur Pembelajaran'
            }}
          </p>
          <h2
            id="curriculum-heading"
            class="curriculum-heading"
          >
            Eksplorasi Kurikulum &amp; Ekstrakurikuler
          </h2>
          <p
            v-if="academic?.classrooms.length"
            class="curriculum-meta"
          >
            Rombongan belajar aktif: {{ academic.classrooms.join(', ') }}
          </p>
        </div>
      </div>

      <div
        v-if="loading"
        role="status"
        class="curriculum-state"
      >
        <p class="state-title">Memuat struktur kurikulum madrasah...</p>
        <div class="skeleton-grid">
          <div class="skeleton-bar" />
          <div class="skeleton-bar" />
          <div class="skeleton-bar" />
        </div>
      </div>

      <div
        v-else-if="error"
        role="alert"
        class="curriculum-state curriculum-state--error"
      >
        <p class="state-title">
          Data kurikulum sedang tidak dapat dimuat dari layanan akademik.
        </p>
        <button
          type="button"
          class="state-retry-btn"
          @click="emit('retry')"
        >
          Muat ulang
        </button>
      </div>

      <div
        v-else-if="!hasData"
        class="curriculum-state"
      >
        <p class="state-title">
          Data kurikulum belum tersedia untuk tahun ajaran berjalan.
        </p>
        <p class="state-subtitle">
          Informasi mata pelajaran dan ekstrakurikuler akan muncul otomatis
          setelah disinkronkan oleh layanan akademik.
        </p>
      </div>

      <div
        v-else
        class="curriculum-explorer"
      >
        <div class="explorer-toolbar">
          <div
            role="tablist"
            aria-label="Tingkat kelas dan ekstrakurikuler"
            class="explorer-tabs"
          >
            <button
              v-for="tab in tabs"
              :key="tab.id"
              type="button"
              role="tab"
              :aria-selected="activeTabId === tab.id"
              class="explorer-tab"
              :class="{ 'explorer-tab--active': activeTabId === tab.id }"
              @click="selectTab(tab.id)"
            >
              {{ tab.label }}
            </button>
          </div>

          <div class="explorer-filter">
            <label
              for="curriculum-filter"
              class="filter-label"
            >
              Saring mata pelajaran atau ekstrakurikuler
            </label>
            <div class="filter-input-row">
              <input
                id="curriculum-filter"
                v-model="keyword"
                type="search"
                class="filter-input"
                placeholder="Cari mapel, kode, atau ekskul..."
              />
              <button
                v-if="keyword.length > 0"
                type="button"
                class="filter-clear-btn"
                @click="keyword = ''"
              >
                Atur Ulang
              </button>
            </div>
          </div>
        </div>

        <CurriculumSubjectList
          :is-extracurricular-tab="activeTabId === 'ekstrakurikuler'"
          :active-grade="activeGrade"
          :filtered-subject-groups="filteredSubjectGroups"
          :filtered-extracurriculars="filteredExtracurriculars"
          :keyword="keyword"
        />
      </div>
    </div>
  </section>
</template>
