<script setup lang="ts">
import { computed } from 'vue'
import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import { PageCard, ServiceUnavailable } from '@mts241alikhlash/ui'
import { Printer } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import AttendanceUploadDialog from '../components/AttendanceUploadDialog.vue'
import PrintDataTable from '../components/PrintDataTable.vue'
import { buildPrintEventColumns } from '../components/printEventColumns'
import PrintEventFilters from '../components/PrintEventFilters.vue'
import PrintPreviewDialog from '../components/PrintPreviewDialog.vue'
import {
  buildStaffDayColumns,
  type StaffDayEntry,
} from '../components/staffAttendanceColumns'
import { useAttendanceScans } from '../composables/useAttendanceScans'
import { useStaffAttendanceView } from '../composables/useStaffAttendanceView'
import StaffAttendanceSheet from '../documents/StaffAttendanceSheet.vue'

const {
  eventId,
  activeEvent,
  filteredEvents,
  filteredDays,
  loading,
  error,
  semesterId,
  status,
  search,
  page,
  pageSize,
  previewOpen,
  daySheet,
  printList,
  signers,
  printingAll,
  goTo,
  reloadCurrent,
  printAll,
  printEvent,
  openPreview,
  printDay,
  printSheets,
} = useStaffAttendanceView()

const eventColumns = buildPrintEventColumns({
  onView: (event) => goTo(event.id),
  onPrint: (event) => void printEvent(event),
})

const scans = useAttendanceScans('STAFF', eventId)
const { canUpload, targets, uploadOpen } = scans

const scanTarget = (day: StaffDayEntry) => ({
  key: day.id,
  label: formatDate(day.startsAt, 'weekdayLong'),
  day: day.id,
})

const dayColumns = computed(() =>
  buildStaffDayColumns({
    onPreview: openPreview,
    onPrint: (day) => void printDay(day),
    scanOf: (day) => scans.scanOf(scanTarget(day)),
    onDownload: scans.download,
    onUpload: canUpload.value
      ? (day) => scans.startUpload(scanTarget(day))
      : undefined,
  }),
)
</script>

<template>
  <PageCard
    :title="
      activeEvent ? activeEvent.name : 'Daftar Hadir Pengawas dan Teknisi'
    "
    :back-label="activeEvent ? 'Kembali ke daftar periode' : undefined"
    class="print-body"
    @back="goTo(null)"
  >
    <template #actions>
      <Button
        v-if="activeEvent"
        class="shrink-0"
        :disabled="loading || filteredDays.length === 0 || printingAll"
        @click="printAll"
      >
        <Printer class="size-4" /> {{ printingAll ? 'Menyiapkan…' : 'Cetak' }}
      </Button>
    </template>
    <ServiceUnavailable
      v-if="error"
      subject="Daftar hadir pengawas"
      :message="error"
      :is-retrying="loading"
      :retry="reloadCurrent"
    />
    <PrintDataTable
      v-else-if="!activeEvent"
      v-model:page="page"
      v-model:page-size="pageSize"
      v-model:search="search"
      show-search
      search-label="Cari periode"
      :columns="eventColumns"
      :data="filteredEvents"
      :loading="loading"
      item-label="periode"
      :empty-message="
        search
          ? 'Tidak ada data yang cocok dengan pencarian.'
          : 'Belum ada periode ujian.'
      "
      @row-click="goTo($event.id)"
    >
      <template #filters>
        <PrintEventFilters
          v-model:semester-id="semesterId"
          v-model:status="status"
        />
      </template>
    </PrintDataTable>
    <PrintDataTable
      v-else
      v-model:page="page"
      v-model:page-size="pageSize"
      v-model:search="search"
      show-search
      hide-pagination
      search-label="Cari hari, ruangan, atau pengawas"
      :columns="dayColumns"
      :data="filteredDays"
      :loading="loading"
      item-label="hari"
      :empty-message="
        search
          ? 'Tidak ada data yang cocok dengan pencarian.'
          : 'Belum ada jadwal pengawas pada periode ini.'
      "
      @row-click="openPreview"
    />
    <template #dialogs>
      <AttendanceUploadDialog
        v-if="eventId"
        v-model:open="uploadOpen"
        :event-id="eventId"
        kind="STAFF"
        title="Unggah Daftar Hadir Pengawas dan Teknisi"
        :targets="targets"
        @done="scans.load"
      />
      <PrintPreviewDialog
        v-model:open="previewOpen"
        title="Pratinjau Daftar Hadir Pengawas dan Teknisi"
        description="Pengawas di halaman pertama, teknisi di halaman berikutnya."
        :print-disabled="daySheet === null"
        @print="printSheets"
      >
        <StaffAttendanceSheet
          v-if="daySheet"
          :date="daySheet.date"
          :supervisors="daySheet.supervisors"
          :technicians="daySheet.technicians"
          :signers="signers"
        />
        <p
          v-else
          class="text-control text-muted-foreground"
        >
          Pilih hari untuk melihat pratinjau.
        </p>
      </PrintPreviewDialog>
      <div
        v-if="printList.length > 0"
        class="print-only"
      >
        <div class="print-stack">
          <StaffAttendanceSheet
            v-for="sheet in printList"
            :key="sheet.key"
            stacked
            :date="sheet.date"
            :supervisors="sheet.supervisors"
            :technicians="sheet.technicians"
            :signers="signers"
          />
        </div>
      </div>
    </template>
  </PageCard>
</template>
