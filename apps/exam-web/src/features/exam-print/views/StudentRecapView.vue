<script setup lang="ts">
import { PageCard, ServiceUnavailable } from '@mts241alikhlash/ui'
import { Printer } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import StudentRecapDialogs from '../components/StudentRecapDialogs.vue'
import StudentRecapTables from '../components/StudentRecapTables.vue'
import { useStudentRecapData } from '../composables/useStudentRecapData'
import { useStudentRecapPrint } from '../composables/useStudentRecapPrint'

const {
  people,
  peopleLoaded,
  semesterId,
  status,
  gradeFilter,
  search,
  page,
  pageSize,
  loading,
  hasFailedLoad,
  retryFailedLoads,
  activeEvent,
  activeSubject,
  activeClass,
  gradeOptions,
  filteredEvents,
  filteredSubjects,
  filteredSubjectClasses,
  filteredPeople,
  pageTitle,
  backTarget,
  printTargetsList,
  subjectName,
  schedulesOfEvent,
  goTo,
} = useStudentRecapData()

const {
  printing,
  previewOpen,
  preview,
  scorePreviewOpen,
  scorePreview,
  printList,
  scorePrintList,
  printDialogOpen,
  printDialogSchedules,
  printDialogInitialGrade,
  printSchedules,
  printScoreSheets,
  openPrintDialog,
  handlePrintConfirm,
  openScorePreview,
  openPreview,
} = useStudentRecapPrint({ activeClass, subjectName })
</script>

<template>
  <PageCard
    :title="pageTitle"
    :back-label="backTarget ? backTarget.label : undefined"
    class="print-body"
    @back="backTarget && goTo(backTarget.eventId, backTarget.subjectId)"
  >
    <template #actions>
      <Button
        v-if="activeEvent"
        class="shrink-0"
        :disabled="loading || printing || printTargetsList.length === 0"
        @click="
          openPrintDialog(
            printTargetsList,
            activeSubject && !activeClass ? gradeFilter : 'ALL',
          )
        "
      >
        <Printer class="size-4" />
        {{ printing ? 'Menyiapkan…' : 'Cetak' }}
      </Button>
    </template>

    <ServiceUnavailable
      v-if="hasFailedLoad"
      subject="Rekap siswa"
      message="Terjadi kesalahan saat mengambil daftar ujian atau siswa."
      :retry="retryFailedLoads"
    />

    <StudentRecapTables
      v-else
      v-model:semester-id="semesterId"
      v-model:status="status"
      v-model:grade-filter="gradeFilter"
      v-model:search="search"
      v-model:page="page"
      v-model:page-size="pageSize"
      :active-event="activeEvent"
      :active-subject="activeSubject"
      :active-class="activeClass"
      :grade-options="gradeOptions"
      :filtered-events="filteredEvents"
      :filtered-subjects="filteredSubjects"
      :filtered-subject-classes="filteredSubjectClasses"
      :filtered-people="filteredPeople"
      :loading="loading"
      @navigate="(e, s, c) => goTo(e, s, c)"
      @print-event="(e) => openPrintDialog(schedulesOfEvent(e))"
      @print-targets="(list) => openPrintDialog(list)"
      @score-preview="(k) => void openScorePreview(k)"
      @person-preview="(p) => void openPreview(p)"
      @person-print="
        (p) => activeClass && void printSchedules([activeClass], p.studentId)
      "
    />

    <template #dialogs>
      <StudentRecapDialogs
        v-model:preview-open="previewOpen"
        v-model:score-preview-open="scorePreviewOpen"
        v-model:print-dialog-open="printDialogOpen"
        :printing="printing"
        :preview="preview"
        :score-preview="scorePreview"
        :print-list="printList"
        :score-print-list="scorePrintList"
        :print-dialog-schedules="printDialogSchedules"
        :print-dialog-initial-grade="printDialogInitialGrade"
        :known-schedule-id="activeClass?.id"
        :known-people="peopleLoaded ? people : undefined"
        :subject-of="subjectName"
        @print-detail="
          (schedule, studentId) => void printSchedules([schedule], studentId)
        "
        @print-score="(schedule) => void printScoreSheets([schedule])"
        @confirm-print="handlePrintConfirm"
      />
    </template>
  </PageCard>
</template>
