<script setup lang="ts">
import { formatTime } from '@mts241alikhlash/web-shared/utils/format'
import LetterheadKop from '@/features/exam-room/components/LetterheadKop.vue'
import { useCardHeaderFor } from '@/features/exam-room/components/cardHeader'
import type { ExamType } from '@/features/exam-shared/examType'
import type { ScoreSheetStudent } from './scoreSheet'

const props = withDefaults(
  defineProps<{
    subject: string
    classroom: string
    kind: string
    maxScore: number
    examType: ExamType
    semesterId: string
    date: string
    startsAt: string
    endsAt: string
    students: ScoreSheetStudent[]
    stacked?: boolean
  }>(),
  { stacked: false },
)

const header = useCardHeaderFor(() => ({
  type: props.examType,
  semesterId: props.semesterId,
}))
</script>

<template>
  <div :class="stacked ? 'space-y-6' : 'print-stack space-y-6'">
    <section class="print-room score-sheet">
      <div class="print-sheet space-y-1">
        <div class="sheet-head space-y-1">
          <LetterheadKop />
          <div class="space-y-0.5">
            <p class="sheet-title">Score Sheet</p>
            <p class="sheet-subtitle">{{ header.title }}</p>
            <p class="sheet-subtitle">{{ header.period }}</p>
          </div>
          <table class="sheet-meta">
            <colgroup>
              <col class="meta-label" />
              <col class="meta-colon" />
              <col class="meta-value" />
              <col class="meta-label" />
              <col class="meta-colon" />
              <col class="meta-value" />
            </colgroup>
            <tbody>
              <tr>
                <td>Mata Pelajaran</td>
                <td>:</td>
                <td>{{ subject }}</td>
                <td>Hari, Tanggal</td>
                <td>:</td>
                <td>{{ date }}</td>
              </tr>
              <tr>
                <td>Kelas</td>
                <td>:</td>
                <td>{{ classroom }}</td>
                <td>Mulai</td>
                <td>:</td>
                <td>{{ formatTime(startsAt) }}</td>
              </tr>
              <tr>
                <td>Jenis</td>
                <td>:</td>
                <td>Offline · {{ kind }}</td>
                <td>Selesai</td>
                <td>:</td>
                <td>{{ formatTime(endsAt) }}</td>
              </tr>
              <tr>
                <td>Nilai Maksimal</td>
                <td>:</td>
                <td>{{ maxScore }}</td>
              </tr>
            </tbody>
          </table>
        </div>

        <table class="sheet-table">
          <colgroup>
            <col class="col-no" />
            <col class="col-number" />
            <col class="col-name" />
            <col class="col-score" />
            <col class="col-note" />
          </colgroup>
          <thead>
            <tr>
              <th>No</th>
              <th>No. Peserta</th>
              <th>Nama</th>
              <th>Score</th>
              <th>Catatan</th>
            </tr>
          </thead>
          <tbody>
            <tr
              v-for="(student, index) in students"
              :key="student.studentId"
              :class="student.absent ? 'is-absent' : undefined"
            >
              <td class="is-center">{{ index + 1 }}</td>
              <td class="is-center">{{ student.participantNumber ?? '-' }}</td>
              <td class="col-name">{{ student.name ?? '-' }}</td>
              <td class="is-center">
                <span v-if="student.absent">TIDAK HADIR</span>
                <span
                  v-else
                  class="score-box"
                />
              </td>
              <td />
            </tr>
          </tbody>
        </table>

        <div class="sheet-signatures">
          <div class="sheet-signature">
            <p>Guru Mata Pelajaran</p>
            <div class="sheet-signature-space" />
            <p class="sheet-signature-name">
              (.................................)
            </p>
          </div>
        </div>
      </div>
    </section>
  </div>
</template>

<style scoped src="./score-sheet.css" />
