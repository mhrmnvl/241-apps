<script setup lang="ts">
import { PageCard, ServiceUnavailable } from '@mts241alikhlash/ui'
import { Printer } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import {
  buildScheduleDayColumns,
  buildScheduleEventColumns,
} from '../components/examScheduleColumns'
import PrintDataTable from '../components/PrintDataTable.vue'
import PrintPreviewDialog from '../components/PrintPreviewDialog.vue'
import { useExamScheduleView } from '../composables/useExamScheduleView'
import ExamScheduleDocument from '../documents/ExamScheduleDocument.vue'

const {
  events,
  days,
  allSchedules,
  activeEvent,
  activePrintEvent,
  loading,
  error,
  page,
  pageSize,
  previewOpen,
  previewDay,
  printList,
  printing,
  load,
  openEvent,
  goBack,
  openPreview,
  printSchedules,
  printEventSchedules,
} = useExamScheduleView()

const eventColumns = buildScheduleEventColumns({
  onOpen: openEvent,
  onPrint: (event) => void printEventSchedules(event),
})

const dayColumns = buildScheduleDayColumns({
  onPreview: openPreview,
  onPrint: (day) => void printSchedules(day.schedules),
})
</script>

<template>
  <PageCard
    :title="activeEvent ? activeEvent.name : 'Jadwal Ujian'"
    :back-label="activeEvent ? 'Kembali ke Periode Ujian' : undefined"
    class="print-body"
    @back="goBack"
  >
    <template #actions>
      <Button
        v-if="activeEvent"
        class="shrink-0"
        :disabled="loading || printing || allSchedules.length === 0"
        @click="printSchedules(allSchedules)"
      >
        <Printer class="size-4" />
        Cetak
      </Button>
    </template>

    <ServiceUnavailable
      v-if="error"
      subject="Jadwal ujian"
      :message="error"
      :is-retrying="loading"
      :retry="load"
    />
    <PrintDataTable
      v-else-if="activeEvent === null"
      v-model:page="page"
      v-model:page-size="pageSize"
      :columns="eventColumns"
      :data="events"
      :loading="loading"
      item-label="periode ujian"
      empty-message="Belum ada periode ujian."
      @row-click="openEvent"
    />
    <PrintDataTable
      v-else
      v-model:page="page"
      v-model:page-size="pageSize"
      :columns="dayColumns"
      :data="days"
      :loading="loading"
      item-label="hari"
      empty-message="Belum ada jadwal pada periode ini."
      @row-click="openPreview"
    />

    <template #dialogs>
      <PrintPreviewDialog
        v-model:open="previewOpen"
        title="Pratinjau Jadwal Ujian"
        description="Jadwal ujian satu hari sebelum dicetak."
        :print-disabled="printing || previewDay === null"
        @print="previewDay && printSchedules(previewDay.schedules)"
      >
        <ExamScheduleDocument
          v-if="previewDay && activeEvent"
          :event="activeEvent"
          :schedules="previewDay.schedules"
        />
      </PrintPreviewDialog>
      <div
        v-if="printList.length > 0 && activePrintEvent"
        class="print-only"
      >
        <ExamScheduleDocument
          :event="activePrintEvent"
          :schedules="printList"
        />
      </div>
    </template>
  </PageCard>
</template>
