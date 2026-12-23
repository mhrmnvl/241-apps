<script setup lang="ts">
import { formatNumber } from '@mts241alikhlash/web-shared/utils/format'
import { computed } from 'vue'
import LetterheadKop from '@/features/exam-room/components/LetterheadKop.vue'
import { useCardHeader } from '@/features/exam-room/components/cardHeader'
import QuestionHtml from '@/features/exam-bank/components/QuestionHtml.vue'
import { answerText } from '@/features/exam-grading/types'
import type { GradingItem } from '@/features/exam-grading/types'
import type { GradingSheetStudent } from './gradingSheet'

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

const maxOf = (items: GradingItem[]): number =>
  items.reduce((sum, item) => sum + item.points, 0)

const teacherName = computed(() =>
  props.teacher === '' ? '(.................................)' : props.teacher,
)

const answerOf = (item: GradingItem): string => answerText(item.answer).trim()
const shownAnswer = (item: GradingItem): string =>
  answerOf(item) === '' ? '-' : answerOf(item)
</script>

<template>
  <div
    :class="
      stacked
        ? 'space-y-6 break-after-page last:break-after-auto'
        : 'print-stack space-y-6'
    "
  >
    <section
      v-for="student in students"
      :key="student.key"
      class="print-room grading-sheet"
    >
      <div class="print-sheet space-y-1">
        <LetterheadKop />
        <div class="space-y-0.5">
          <p class="sheet-title">Lembar Pemeriksaan Jawaban Uraian</p>
          <p class="sheet-subtitle">{{ header.title }}</p>
          <p class="sheet-subtitle">{{ header.period }}</p>
        </div>

        <div class="sheet-meta">
          <table class="meta-left">
            <tbody>
              <tr>
                <td class="sheet-label">Nomor Peserta</td>
                <td class="sheet-colon">:</td>
                <td class="sheet-value">
                  {{ student.participantNumber ?? '-' }}
                </td>
              </tr>
              <tr>
                <td class="sheet-label">Nama Peserta</td>
                <td class="sheet-colon">:</td>
                <td class="sheet-value">
                  {{ student.name ?? '-'
                  }}{{ student.makeup ? ' (Susulan)' : '' }}
                </td>
              </tr>
              <tr>
                <td class="sheet-label">Kelas</td>
                <td class="sheet-colon">:</td>
                <td class="sheet-value">{{ classroom }}</td>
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
              <tr>
                <td class="sheet-label">Mata Pelajaran</td>
                <td class="sheet-colon">:</td>
                <td class="sheet-value">{{ subject }}</td>
              </tr>
            </tbody>
          </table>
        </div>

        <table class="sheet-table">
          <colgroup>
            <col class="col-no" />
            <col class="col-body" />
            <col class="col-score" />
          </colgroup>
          <thead>
            <tr>
              <th class="col-no">No</th>
              <th class="is-left">Soal dan Jawaban</th>
              <th class="col-score">Nilai</th>
            </tr>
          </thead>
          <tbody>
            <template
              v-for="item in student.items"
              :key="item.questionId"
            >
              <tr class="item-soal">
                <td class="col-no">{{ item.number }}</td>
                <td class="col-body">
                  <p class="item-label">Soal</p>
                  <QuestionHtml :html="item.bodyHtml" />
                </td>
                <td class="col-score" />
              </tr>
              <tr class="item-jawab">
                <td class="col-no" />
                <td class="col-body item-answer">
                  <p class="item-label">Jawaban</p>
                  <p>{{ shownAnswer(item) }}</p>
                </td>
                <td class="col-score">
                  <span class="score-line">………</span>
                  <span class="score-max">
                    / {{ formatNumber(item.points) }}
                  </span>
                </td>
              </tr>
            </template>
            <tr v-if="student.items.length === 0">
              <td
                class="is-center"
                colspan="3"
              >
                Tidak ada soal uraian untuk diperiksa.
              </td>
            </tr>
            <tr>
              <td
                class="is-right"
                colspan="2"
              >
                Jumlah nilai uraian
              </td>
              <td class="col-score">
                <span class="score-line">………</span>
                <span class="score-max">
                  / {{ formatNumber(maxOf(student.items)) }}
                </span>
              </td>
            </tr>
          </tbody>
        </table>

        <div class="sheet-signatures">
          <div class="sheet-signature">
            <p>Pemeriksa</p>
            <div class="sheet-signature-space" />
            <p class="sheet-signature-name">{{ teacherName }}</p>
          </div>
        </div>
      </div>
    </section>
  </div>
</template>

<style scoped src="./grading-recap-sheet.css" />
