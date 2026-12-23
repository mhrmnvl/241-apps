<script setup lang="ts">
import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import { Printer } from '@lucide/vue'
import { BackButton } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import GradingSheetTables from '../components/GradingSheetTables.vue'
import PrintPreviewDialog from '../components/PrintPreviewDialog.vue'
import { useGradingSheetView } from '../composables/useGradingSheetView'
import GradingSheet from '../documents/GradingSheet.vue'
import { formatPrintRange } from '../format'

const {
  isExam,
  semesterId,
  status,
  search,
  gradeFilter,
  page,
  pageSize,
  loading,
  peopleLoading,
  dayId,
  subjectId,
  activeEvent,
  activeDay,
  activeSubject,
  activeClass,
  atEventList,
  gradeOptions,
  filteredEvents,
  filteredDays,
  filteredSubjects,
  filteredClasses,
  filteredPeople,
  pageTitle,
  backLabel,
  printLabel,
  printTargets,
  printing,
  previewOpen,
  preview,
  printList,
  goTo,
  goBack,
  printSchedules,
  printEvent,
  openPreview,
} = useGradingSheetView()
</script>

<template>
  <div class="print-body flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <div class="flex min-w-0 items-center gap-3">
          <BackButton
            v-if="activeEvent || activeDay"
            :label="backLabel"
            @click="goBack"
          />
          <CardTitle size="lg">{{ pageTitle }}</CardTitle>
        </div>
        <Button
          v-if="!atEventList"
          class="shrink-0"
          :disabled="loading || printing || printTargets.length === 0"
          @click="printSchedules(printTargets)"
        >
          <Printer class="size-4" />
          {{ printing ? 'Menyiapkan…' : printLabel }}
        </Button>
      </CardHeader>
      <CardContent
        variant="standard"
        class="flex min-h-0 flex-1 flex-col overflow-auto"
      >
        <GradingSheetTables
          v-model:semester-id="semesterId"
          v-model:status="status"
          v-model:search="search"
          v-model:grade-filter="gradeFilter"
          v-model:page="page"
          v-model:page-size="pageSize"
          :is-exam="isExam"
          :at-event-list="atEventList"
          :active-event="activeEvent"
          :active-day="activeDay"
          :active-subject="activeSubject"
          :active-class="activeClass"
          :day-id="dayId"
          :subject-id="subjectId"
          :grade-options="gradeOptions"
          :filtered-events="filteredEvents"
          :filtered-days="filteredDays"
          :filtered-subjects="filteredSubjects"
          :filtered-classes="filteredClasses"
          :filtered-people="filteredPeople"
          :print-targets="printTargets"
          :loading="loading"
          :people-loading="peopleLoading"
          @navigate="(e, d, s, c) => goTo(e, d ?? null, s ?? null, c ?? null)"
          @preview="(p) => void openPreview(p)"
          @print-event="(e) => void printEvent(e)"
          @print-schedules="(t, s) => void printSchedules(t, s)"
        />
      </CardContent>
      <CardFooter plain />
    </Card>

    <PrintPreviewDialog
      v-model:open="previewOpen"
      title="Pratinjau Lembar Pemeriksaan Uraian"
      description="Lembar jawaban uraian satu siswa untuk diperiksa."
      :print-disabled="preview === null || printing"
      @print="
        preview &&
        printSchedules([preview.schedule], preview.students[0]?.studentId)
      "
    >
      <GradingSheet
        v-if="preview"
        :subject="preview.subject"
        :classroom="preview.schedule.classroomName ?? '-'"
        :date="formatDate(preview.schedule.startsAt, 'weekdayLong')"
        :time-range="
          formatPrintRange(preview.schedule.startsAt, preview.schedule.endsAt)
        "
        :teacher="preview.teacher"
        :students="preview.students"
        stacked
      />
    </PrintPreviewDialog>

    <div
      v-if="printList.length > 0"
      class="print-only"
    >
      <div class="print-stack">
        <GradingSheet
          v-for="sheet in printList"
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
  </div>
</template>
