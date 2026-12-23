<script setup lang="ts">
import { formatNumber } from '@mts241alikhlash/web-shared/utils/format'
import { computed } from 'vue'
import LetterheadKop from '@/features/exam-room/components/LetterheadKop.vue'
import { useCardHeader } from '@/features/exam-room/components/cardHeader'
import type { GradingSheetStudent } from './gradingSheet'
import {
  activeScoreColumns,
  formatTotalScore,
  scoreOfType,
} from './studentScoreRecap'

const header = useCardHeader()

const props = defineProps<{
  subject: string
  classroom: string
  date: string
  timeRange: string
  teacher: string
  students: GradingSheetStudent[]
  stacked?: boolean
}>()

const typeColumns = computed(() => activeScoreColumns(props.students))

const teacherName = computed(() =>
  props.teacher === '' ? '(.................................)' : props.teacher,
)

const displayTeacher = computed(() =>
  props.teacher === '' ? '-' : props.teacher,
)

function cellScore(
  student: GradingSheetStudent,
  type: (typeof typeColumns.value)[number]['type'],
): string {
  const score = scoreOfType(student, type)
  return score === null ? '-' : formatNumber(score)
}
</script>

<template>
  <section
    :class="[
      'print-room student-score-recap-sheet',
      stacked && 'break-after-page last:break-after-auto',
    ]"
  >
    <div class="print-sheet space-y-2">
      <LetterheadKop />
      <div class="space-y-0.5">
        <p class="sheet-title">Rekap Nilai Siswa</p>
        <p class="sheet-subtitle">{{ header.title }}</p>
        <p class="sheet-subtitle">{{ header.period }}</p>
      </div>

      <div class="sheet-meta">
        <table class="meta-left">
          <tbody>
            <tr>
              <td class="sheet-label">Mata Pelajaran</td>
              <td class="sheet-colon">:</td>
              <td class="sheet-value">{{ subject }}</td>
            </tr>
            <tr>
              <td class="sheet-label">Kelas</td>
              <td class="sheet-colon">:</td>
              <td class="sheet-value">{{ classroom }}</td>
            </tr>
            <tr>
              <td class="sheet-label">Guru Mapel</td>
              <td class="sheet-colon">:</td>
              <td class="sheet-value">{{ displayTeacher }}</td>
            </tr>
          </tbody>
        </table>
        <table class="meta-right">
          <tbody>
            <tr>
              <td class="sheet-label">Hari, Tanggal</td>
              <td class="sheet-colon">:</td>
              <td class="sheet-value">{{ date }}</td>
            </tr>
            <tr>
              <td class="sheet-label">Waktu</td>
              <td class="sheet-colon">:</td>
              <td class="sheet-value">{{ timeRange }}</td>
            </tr>
          </tbody>
        </table>
      </div>

      <table class="sheet-table">
        <thead>
          <tr>
            <th class="col-no">No</th>
            <th class="col-number">No. Peserta</th>
            <th class="is-left">Nama Siswa</th>
            <th
              v-for="column in typeColumns"
              :key="column.type"
              class="col-type"
            >
              {{ column.label }} ({{ formatNumber(column.maxPoints) }})
            </th>
            <th class="col-total">Total Nilai</th>
          </tr>
        </thead>
        <tbody>
          <tr
            v-for="(student, index) in students"
            :key="student.key"
          >
            <td class="col-no">{{ index + 1 }}</td>
            <td class="col-number">{{ student.participantNumber ?? '-' }}</td>
            <td class="is-left">
              {{ student.name ?? '-' }}{{ student.makeup ? ' (Susulan)' : '' }}
            </td>
            <td
              v-for="column in typeColumns"
              :key="column.type"
              class="col-type"
            >
              {{ cellScore(student, column.type) }}
            </td>
            <td class="col-total font-bold">
              {{ formatTotalScore(student) }}
            </td>
          </tr>
          <tr v-if="students.length === 0">
            <td
              class="is-center"
              :colspan="4 + typeColumns.length"
            >
              Belum ada siswa yang menyelesaikan ujian ini.
            </td>
          </tr>
        </tbody>
      </table>

      <div class="sheet-signatures">
        <div class="sheet-signature">
          <p>Guru Mata Pelajaran</p>
          <div class="sheet-signature-space" />
          <p class="sheet-signature-name">{{ teacherName }}</p>
        </div>
      </div>
    </div>
  </section>
</template>

<style scoped src="./grading-recap-sheet.css" />
