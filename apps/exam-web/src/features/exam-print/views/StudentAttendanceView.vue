<script setup lang="ts">
import { PageCard, ServiceUnavailable } from '@mts241alikhlash/ui'
import {
  formatDate,
  toDateInput,
} from '@mts241alikhlash/web-shared/utils/format'
import { Printer } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import AttendanceUploadDialog from '../components/AttendanceUploadDialog.vue'
import PrintPreviewDialog from '../components/PrintPreviewDialog.vue'
import StudentAttendanceTables from '../components/StudentAttendanceTables.vue'
import { useAttendanceScans } from '../composables/useAttendanceScans'
import { useStudentAttendanceView } from '../composables/useStudentAttendanceView'
import AttendanceSheet from '../documents/AttendanceSheet.vue'
import type { AttendanceRoom } from '../utils/attendanceUnits'

const {
  eventId,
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

const scans = useAttendanceScans('STUDENT', eventId)
const { canUpload, targets, uploadOpen } = scans

const scanTarget = (room: AttendanceRoom) => ({
  key: room.key,
  label: `${room.roomName}, ${room.subject}`,
  day: toDateInput(room.startsAt),
  roomId: room.roomId,
  slotId: room.slotId ?? undefined,
})
</script>

<template>
  <PageCard
    :title="pageTitle"
    :back-label="activeEvent ? backLabel : undefined"
    class="print-body"
    @back="goBack"
  >
    <template #actions>
      <Button
        v-if="activeEvent"
        class="shrink-0"
        :disabled="loading || printing || printTargets.length === 0"
        @click="printRooms(printTargets)"
      >
        <Printer class="size-4" />
        Cetak
      </Button>
    </template>

    <ServiceUnavailable
      v-if="error"
      subject="Daftar hadir peserta"
      :message="error"
      :is-retrying="loading"
      :retry="reloadCurrent"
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
      :can-upload="canUpload"
      :scan-of="(room) => scans.scanOf(scanTarget(room))"
      @navigate="(e, d, s) => goTo(e, d ?? null, s ?? null)"
      @preview="openPreview"
      @print-event="(e) => void printEvent(e)"
      @print-rooms="(r) => void printRooms(r)"
      @upload="scans.startUpload(scanTarget($event))"
      @download="scans.download"
    />

    <template #dialogs>
      <AttendanceUploadDialog
        v-if="eventId"
        v-model:open="uploadOpen"
        :event-id="eventId"
        kind="STUDENT"
        title="Unggah Daftar Hadir Peserta"
        :targets="targets"
        @done="scans.load"
      />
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
    </template>
  </PageCard>
</template>
