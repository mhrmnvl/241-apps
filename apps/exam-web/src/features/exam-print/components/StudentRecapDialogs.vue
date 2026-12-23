<script setup lang="ts">
import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import type { GradingSchedule } from '@/features/exam-grading/types'
import type { RecapPrintConfirmPayload } from '../documents/studentScoreRecap'
import StudentRecapSheet from '../documents/StudentRecapSheet.vue'
import StudentScoreRecapSheet from '../documents/StudentScoreRecapSheet.vue'
import { formatPrintRange } from '../format'
import type {
  LoadedSheet,
  SessionPerson,
} from '../services/gradingSheetService'
import PrintPreviewDialog from './PrintPreviewDialog.vue'
import StudentRecapPrintDialog from './StudentRecapPrintDialog.vue'

defineProps<{
  printing: boolean
  previewOpen: boolean
  preview: LoadedSheet | null
  scorePreviewOpen: boolean
  scorePreview: LoadedSheet | null
  printList: LoadedSheet[]
  scorePrintList: LoadedSheet[]
  printDialogOpen: boolean
  printDialogSchedules: GradingSchedule[]
  printDialogInitialGrade: string
  knownScheduleId?: string
  knownPeople?: SessionPerson[]
  subjectOf: (schedule: GradingSchedule) => string
}>()

const emit = defineEmits<{
  'update:previewOpen': [value: boolean]
  'update:scorePreviewOpen': [value: boolean]
  'update:printDialogOpen': [value: boolean]
  printDetail: [schedule: GradingSchedule, studentId: string]
  printScore: [schedule: GradingSchedule]
  confirmPrint: [payload: RecapPrintConfirmPayload]
}>()
</script>

<template>
  <PrintPreviewDialog
    :open="previewOpen"
    title="Pratinjau Rekap Soal Siswa"
    description="Rekap soal, kunci jawaban, dan jawaban siswa untuk arsip."
    :print-disabled="preview === null || printing"
    @update:open="emit('update:previewOpen', $event)"
    @print="
      preview &&
      preview.students[0] &&
      emit('printDetail', preview.schedule, preview.students[0].studentId)
    "
  >
    <StudentRecapSheet
      v-if="preview"
      :subject="preview.subject"
      :classroom="preview.schedule.classroomName ?? '-'"
      :date="formatDate(preview.schedule.startsAt, 'weekdayLong')"
      :time-range="
        formatPrintRange(preview.schedule.startsAt, preview.schedule.endsAt)
      "
      :students="preview.students"
      stacked
    />
  </PrintPreviewDialog>

  <PrintPreviewDialog
    :open="scorePreviewOpen"
    title="Pratinjau Rekap Nilai Siswa"
    description="Rekap nilai siswa per kelas berdasarkan jenis soal ujian."
    :print-disabled="scorePreview === null || printing"
    @update:open="emit('update:scorePreviewOpen', $event)"
    @print="scorePreview && emit('printScore', scorePreview.schedule)"
  >
    <StudentScoreRecapSheet
      v-if="scorePreview"
      :subject="scorePreview.subject"
      :classroom="scorePreview.schedule.classroomName ?? '-'"
      :date="formatDate(scorePreview.schedule.startsAt, 'weekdayLong')"
      :time-range="
        formatPrintRange(
          scorePreview.schedule.startsAt,
          scorePreview.schedule.endsAt,
        )
      "
      :teacher="scorePreview.teacher"
      :students="scorePreview.students"
    />
  </PrintPreviewDialog>

  <StudentRecapPrintDialog
    :open="printDialogOpen"
    :schedules="printDialogSchedules"
    :initial-grade="printDialogInitialGrade"
    :known-schedule-id="knownScheduleId"
    :known-people="knownPeople"
    :subject-of="subjectOf"
    :printing="printing"
    @update:open="emit('update:printDialogOpen', $event)"
    @confirm="emit('confirmPrint', $event)"
  />

  <div
    v-if="scorePrintList.length > 0"
    class="print-only"
  >
    <div class="print-stack">
      <StudentScoreRecapSheet
        v-for="sheet in scorePrintList"
        :key="sheet.schedule.id"
        :subject="sheet.subject"
        :classroom="sheet.schedule.classroomName ?? '-'"
        :date="formatDate(sheet.schedule.startsAt, 'weekdayLong')"
        :time-range="
          formatPrintRange(sheet.schedule.startsAt, sheet.schedule.endsAt)
        "
        :teacher="sheet.teacher"
        :students="sheet.students"
        stacked
      />
    </div>
  </div>

  <div
    v-if="printList.length > 0"
    class="print-only"
  >
    <div class="print-stack">
      <StudentRecapSheet
        v-for="sheet in printList"
        :key="sheet.schedule.id"
        :subject="sheet.subject"
        :classroom="sheet.schedule.classroomName ?? '-'"
        :date="formatDate(sheet.schedule.startsAt, 'weekdayLong')"
        :time-range="
          formatPrintRange(sheet.schedule.startsAt, sheet.schedule.endsAt)
        "
        :students="sheet.students"
        stacked
      />
    </div>
  </div>
</template>
