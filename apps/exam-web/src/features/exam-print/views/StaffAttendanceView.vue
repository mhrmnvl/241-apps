<script setup lang="ts">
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
import PrintDataTable from '../components/PrintDataTable.vue'
import PrintErrorPanel from '../components/PrintErrorPanel.vue'
import { buildPrintEventColumns } from '../components/printEventColumns'
import PrintEventFilters from '../components/PrintEventFilters.vue'
import PrintPreviewDialog from '../components/PrintPreviewDialog.vue'
import { buildStaffDayColumns } from '../components/staffAttendanceColumns'
import { useStaffAttendanceView } from '../composables/useStaffAttendanceView'
import StaffAttendanceSheet from '../documents/StaffAttendanceSheet.vue'
import { formatEventDate } from '../utils/printViewHelpers'

const {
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
  formatDate: formatEventDate,
  onView: (event) => goTo(event.id),
  onPrint: (event) => void printEvent(event),
})

const dayColumns = buildStaffDayColumns({
  onPreview: openPreview,
  onPrint: (day) => void printDay(day),
})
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
            label="Kembali ke daftar periode"
            @click="goTo(null)"
          />
          <CardTitle size="lg">
            {{
              activeEvent
                ? activeEvent.name
                : 'Daftar Hadir Pengawas dan Teknisi'
            }}
          </CardTitle>
        </div>
        <Button
          v-if="activeEvent"
          class="shrink-0"
          :disabled="loading || filteredDays.length === 0 || printingAll"
          @click="printAll"
        >
          <Printer class="size-4" />
          {{ printingAll ? 'Menyiapkan…' : 'Cetak' }}
        </Button>
      </CardHeader>
      <CardContent
        variant="standard"
        class="flex min-h-0 flex-1 flex-col overflow-auto"
      >
        <PrintErrorPanel
          v-if="error"
          subject="Daftar hadir pengawas"
          :error="error"
          :loading="loading"
          @retry="reloadCurrent"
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
      </CardContent>
      <CardFooter plain />
    </Card>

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
        />
      </div>
    </div>
  </div>
</template>
