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
import PrintErrorPanel from '../components/PrintErrorPanel.vue'
import PrintPreviewDialog from '../components/PrintPreviewDialog.vue'
import StudentAttendanceTables from '../components/StudentAttendanceTables.vue'
import { useStudentAttendanceView } from '../composables/useStudentAttendanceView'
import AttendanceSheet from '../documents/AttendanceSheet.vue'

const {
  activeEvent,
  activeDay,
  activeSubject,
  filteredEvents,
  filteredDays,
  filteredSubjects,
  filteredRooms,
  printTargets,
  loading,
  error,
  semesterId,
  status,
  search,
  page,
  pageSize,
  previewOpen,
  previewRoom,
  batch,
  printing,
  pageTitle,
  backLabel,
  sheetDate,
  goTo,
  goBack,
  reloadCurrent,
  openPreview,
  printRooms,
  printEvent,
  printSheet,
} = useStudentAttendanceView()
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
            v-if="activeEvent"
            :label="backLabel"
            @click="goBack"
          />
          <CardTitle size="lg">{{ pageTitle }}</CardTitle>
        </div>
        <Button
          v-if="activeEvent"
          class="shrink-0"
          :disabled="loading || printing || printTargets.length === 0"
          @click="printRooms(printTargets)"
        >
          <Printer class="size-4" />
          Cetak
        </Button>
      </CardHeader>
      <CardContent
        variant="standard"
        class="flex min-h-0 flex-1 flex-col overflow-auto"
      >
        <PrintErrorPanel
          v-if="error"
          subject="Daftar hadir peserta"
          :error="error"
          :loading="loading"
          @retry="reloadCurrent"
        />
        <StudentAttendanceTables
          v-else
          v-model:semester-id="semesterId"
          v-model:status="status"
          v-model:search="search"
          v-model:page="page"
          v-model:page-size="pageSize"
          :active-event="activeEvent"
          :active-day="activeDay"
          :active-subject="activeSubject"
          :filtered-events="filteredEvents"
          :filtered-days="filteredDays"
          :filtered-subjects="filteredSubjects"
          :filtered-rooms="filteredRooms"
          :loading="loading"
          @navigate="(e, d, s) => goTo(e, d ?? null, s ?? null)"
          @preview="openPreview"
          @print-event="(e) => void printEvent(e)"
          @print-rooms="(r) => void printRooms(r)"
        />
      </CardContent>
      <CardFooter plain />
    </Card>

    <PrintPreviewDialog
      v-model:open="previewOpen"
      title="Pratinjau Daftar Hadir Peserta"
      description="Daftar hadir satu ruangan sebelum dicetak."
      :print-disabled="previewRoom === null"
      @print="printSheet"
    >
      <AttendanceSheet
        v-if="previewRoom"
        :room-name="previewRoom.roomName"
        :date="sheetDate"
        :packages="previewRoom.subject"
        :starts-at="previewRoom.startsAt"
        :ends-at="previewRoom.endsAt"
        :students="previewRoom.students"
        :paginate="false"
        :supervisor-name="previewRoom.supervisorName"
        :technician-name="previewRoom.technicianName"
      />
    </PrintPreviewDialog>

    <div
      v-if="batch.length === 0 && previewRoom !== null && previewOpen"
      class="print-only"
    >
      <AttendanceSheet
        :room-name="previewRoom.roomName"
        :date="sheetDate"
        :packages="previewRoom.subject"
        :starts-at="previewRoom.startsAt"
        :ends-at="previewRoom.endsAt"
        :students="previewRoom.students"
        :supervisor-name="previewRoom.supervisorName"
        :technician-name="previewRoom.technicianName"
      />
    </div>

    <div
      v-if="batch.length > 0"
      class="print-only"
    >
      <div class="print-stack">
        <AttendanceSheet
          v-for="room in batch"
          :key="room.key"
          stacked
          :room-name="room.roomName"
          :date="formatDate(room.startsAt, 'weekdayLong')"
          :packages="room.subject"
          :starts-at="room.startsAt"
          :ends-at="room.endsAt"
          :students="room.students"
          :supervisor-name="room.supervisorName"
          :technician-name="room.technicianName"
        />
      </div>
    </div>
  </div>
</template>
