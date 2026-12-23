<script setup lang="ts">
import type {
  SchoolAcademicExtracurricular,
  SchoolAcademicGrade,
  SchoolAcademicSubjectGroup,
} from '../types'

defineProps<{
  isExtracurricularTab: boolean
  activeGrade: SchoolAcademicGrade | null
  filteredSubjectGroups: (SchoolAcademicSubjectGroup & { label: string })[]
  filteredExtracurriculars: SchoolAcademicExtracurricular[]
  keyword: string
}>()
</script>

<template>
  <div
    role="tabpanel"
    class="explorer-panel"
  >
    <template v-if="isExtracurricularTab">
      <div
        v-if="filteredExtracurriculars.length === 0"
        class="panel-empty"
      >
        <p v-if="keyword.trim()">
          Tidak ada ekstrakurikuler yang cocok dengan "{{ keyword }}".
        </p>
        <p v-else>Belum ada kegiatan ekstrakurikuler aktif.</p>
      </div>
      <ul
        v-else
        class="extra-grid"
      >
        <li
          v-for="extra in filteredExtracurriculars"
          :key="extra.id"
          class="extra-card"
        >
          <h3 class="extra-name">{{ extra.name }}</h3>
          <p
            v-if="extra.description"
            class="extra-desc"
          >
            {{ extra.description }}
          </p>
        </li>
      </ul>
    </template>

    <template v-else-if="activeGrade">
      <p
        v-if="activeGrade.curriculumName"
        class="grade-curriculum-note"
      >
        {{ activeGrade.name }} menggunakan {{ activeGrade.curriculumName }}
      </p>

      <div
        v-if="filteredSubjectGroups.length === 0"
        class="panel-empty"
      >
        <p v-if="keyword.trim()">
          Tidak ada mata pelajaran di {{ activeGrade.name }} yang cocok dengan
          "{{ keyword }}".
        </p>
        <p v-else>
          Belum ada daftar mata pelajaran untuk {{ activeGrade.name }}.
        </p>
      </div>

      <div
        v-else
        class="subject-groups"
      >
        <div
          v-for="group in filteredSubjectGroups"
          :key="group.label"
          class="subject-group-card"
        >
          <h3 class="subject-group-title">{{ group.label }}</h3>
          <ul class="subject-list">
            <li
              v-for="subject in group.subjects"
              :key="`${subject.code ?? ''}-${subject.name}`"
              class="subject-item"
            >
              <span
                v-if="subject.code"
                class="subject-code"
              >
                {{ subject.code }}
              </span>
              <span class="subject-name">{{ subject.name }}</span>
            </li>
          </ul>
        </div>
      </div>
    </template>
  </div>
</template>
