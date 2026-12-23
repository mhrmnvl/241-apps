<script setup lang="ts">
import { formatNumber } from '@mts241alikhlash/web-shared/utils/format'
import { computed } from 'vue'
import LetterheadKop from '@/features/exam-room/components/LetterheadKop.vue'
import { useCardHeader } from '@/features/exam-room/components/cardHeader'
import QuestionHtml from '@/features/exam-bank/components/QuestionHtml.vue'
import { typeLabel } from '@/features/exam-bank/types'
import type { ExamPackagePrintItem } from '@/features/exam-package/types'
import QuestionKeyAnswerCell from './QuestionKeyAnswerCell.vue'

const header = useCardHeader()

const props = defineProps<{
  subject: string
  grade: string
  packageTitle: string
  date: string
  timeRange: string
  items: ExamPackagePrintItem[]
  stacked?: boolean
}>()

const totalPoints = computed(() =>
  props.items.reduce((sum, item) => sum + item.points, 0),
)
</script>

<template>
  <div
    :class="
      stacked
        ? 'space-y-6 break-after-page last:break-after-auto'
        : 'print-stack space-y-6'
    "
  >
    <section class="print-room question-key-sheet">
      <div class="print-sheet space-y-1">
        <LetterheadKop />
        <div class="space-y-0.5">
          <p class="sheet-title">Daftar Soal dan Kunci Jawaban</p>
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
                <td class="sheet-label">Tingkat</td>
                <td class="sheet-colon">:</td>
                <td class="sheet-value">{{ grade }}</td>
              </tr>
              <tr>
                <td class="sheet-label">Paket Soal</td>
                <td class="sheet-colon">:</td>
                <td class="sheet-value">{{ packageTitle }}</td>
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
                <td class="sheet-label">Jumlah Soal</td>
                <td class="sheet-colon">:</td>
                <td class="sheet-value">
                  {{ items.length }} soal · Total nilai
                  {{ formatNumber(totalPoints) }}
                </td>
              </tr>
            </tbody>
          </table>
        </div>

        <table class="sheet-table">
          <colgroup>
            <col class="col-no" />
            <col class="col-body" />
            <col class="col-points" />
          </colgroup>
          <thead>
            <tr>
              <th class="col-no">No</th>
              <th class="is-left">Soal dan Kunci</th>
              <th class="col-points">Nilai</th>
            </tr>
          </thead>
          <tbody>
            <template
              v-for="item in items"
              :key="item.questionId"
            >
              <tr class="item-soal">
                <td class="col-no">{{ item.position }}</td>
                <td class="col-body">
                  <div class="item-head">
                    <span class="item-label">Soal</span>
                    <span class="item-type">{{ typeLabel(item.type) }}</span>
                  </div>
                  <QuestionHtml :html="item.bodyHtml" />
                </td>
                <td class="col-points">{{ formatNumber(item.points) }}</td>
              </tr>
              <tr class="item-jawab">
                <td class="col-no" />
                <td class="col-body">
                  <QuestionKeyAnswerCell :item="item" />
                </td>
                <td class="col-points" />
              </tr>
            </template>
            <tr v-if="items.length === 0">
              <td
                class="is-center"
                colspan="3"
              >
                Belum ada soal pada paket ini.
              </td>
            </tr>
          </tbody>
        </table>
      </div>
    </section>
  </div>
</template>

<style scoped src="./grading-recap-sheet.css" />
