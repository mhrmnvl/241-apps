<script setup lang="ts">
import { formatNumber } from '@mts241alikhlash/web-shared/utils/format'
import LetterheadKop from '@/features/exam-room/components/LetterheadKop.vue'
import { useCardHeader } from '@/features/exam-room/components/cardHeader'
import QuestionHtml from '@/features/exam-bank/components/QuestionHtml.vue'
import { typeLabel } from '@/features/exam-bank/types'
import type { GradingItem } from '@/features/exam-grading/types'
import type { GradingSheetStudent } from './gradingSheet'
import StudentRecapAnswerCell from './StudentRecapAnswerCell.vue'
import { formatTotalScore } from './studentScoreRecap'

const header = useCardHeader()

defineProps<{
  subject: string
  classroom: string
  date: string
  timeRange: string
  students: GradingSheetStudent[]
  stacked?: boolean
}>()

const itemScoreLabel = (item: GradingItem): string =>
  `${item.score == null ? '-' : formatNumber(item.score)} / ${formatNumber(item.points)}`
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
      class="print-room student-recap-sheet"
    >
      <div class="print-sheet space-y-1">
        <LetterheadKop />
        <div class="space-y-0.5">
          <p class="sheet-title">Rekap Soal dan Jawaban Siswa</p>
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
                <td class="sheet-value">{{ student.name ?? '-' }}</td>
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
              <th class="is-left">Soal dan Jawaban Siswa</th>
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
                  <div class="item-head">
                    <span class="item-label">Soal</span>
                    <span class="item-type">
                      {{ typeLabel(item.type) }}
                    </span>
                  </div>
                  <QuestionHtml :html="item.bodyHtml" />
                </td>
                <td class="col-score">{{ itemScoreLabel(item) }}</td>
              </tr>
              <tr class="item-jawab">
                <td class="col-no" />
                <td class="col-body">
                  <StudentRecapAnswerCell :item="item" />
                </td>
                <td class="col-score" />
              </tr>
            </template>
            <tr v-if="student.items.length === 0">
              <td
                class="is-center"
                colspan="3"
              >
                Belum ada soal pada sesi ini.
              </td>
            </tr>
            <tr>
              <td
                class="is-right font-bold"
                colspan="2"
              >
                Total Nilai
              </td>
              <td class="col-score font-bold">
                {{ formatTotalScore(student) }}
              </td>
            </tr>
          </tbody>
        </table>
      </div>
    </section>
  </div>
</template>

<style scoped src="./grading-recap-sheet.css" />
