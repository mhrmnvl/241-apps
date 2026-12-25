<script setup lang="ts">
import { PAGINATION } from '@mts241alikhlash/web-shared/constants/pagination'
import {
  formatDate,
  formatTime,
} from '@mts241alikhlash/web-shared/utils/format'
import { h, nextTick, ref } from 'vue'
import { toast } from 'vue-sonner'
import {
  ActionCell,
  DataTable,
  type DataTableColumnDef,
  DataTableEmpty,
  PageCard,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import { useOfflineSchedules } from '@/features/exam-offline/composables/useOfflineSchedules'
import { examOfflineService } from '@/features/exam-offline/services/examOfflineService'
import {
  offlineKindLabel,
  type OfflineSchedule,
} from '@/features/exam-offline/types'
import ScoreSheet from '../documents/ScoreSheet.vue'
import type { ScoreSheetStudent } from '../documents/scoreSheet'
import { closePrintTab, openPrintTab, printStack } from '../printDocument'
import { waitForPrintImages } from '../printImages'

interface LoadedSheet {
  schedule: OfflineSchedule
  students: ScoreSheetStudent[]
}

const { schedules, loading, listError, refresh } = useOfflineSchedules()
const page = ref(1)
const pageSize = ref(PAGINATION.DEFAULT_PAGE_SIZE)
const printing = ref(false)
const printList = ref<LoadedSheet[]>([])

useBreadcrumbs(() => [
  { title: 'Ujian', href: '#' },
  { title: 'Cetak Dokumen', href: '#' },
  { title: 'Score Sheet', href: '#' },
])

async function loadSheet(schedule: OfflineSchedule): Promise<LoadedSheet> {
  const roster = await examOfflineService.loadRoster(schedule.scheduleId)
  if (!roster.success) throw new Error(roster.error)
  return {
    schedule,
    students: roster.data.map((row) => ({
      studentId: row.studentId,
      participantNumber: row.participantNumber ?? null,
      name: row.name ?? null,
      absent: row.status === 'ABSENT',
    })),
  }
}

async function print(targets: OfflineSchedule[]) {
  if (printing.value || targets.length === 0) return
  printing.value = true
  openPrintTab()
  try {
    const loaded: LoadedSheet[] = []
    for (const schedule of targets) loaded.push(await loadSheet(schedule))
    printList.value = loaded
    await nextTick()
    await waitForPrintImages()
    await printStack()
  } catch (err: unknown) {
    toast.error(
      err instanceof Error && err.message !== ''
        ? err.message
        : 'Gagal memuat daftar siswa.',
    )
  } finally {
    closePrintTab()
    printList.value = []
    printing.value = false
  }
}

const text = (
  id: string,
  header: string,
  read: (row: OfflineSchedule) => string,
): DataTableColumnDef<OfflineSchedule> => ({
  id,
  header,
  meta: { align: 'center', mobileLabel: header, mobileValue: read },
  cell: ({ row }) => read(row.original),
})

const columns: DataTableColumnDef<OfflineSchedule>[] = [
  {
    id: 'subject',
    header: 'Mata Pelajaran',
    meta: { align: 'left', strong: true, mobile: 'title' },
    cell: ({ row }) => row.original.subjectName ?? '-',
  },
  text('classroom', 'Kelas', (row) => row.classroomName ?? '-'),
  text('kind', 'Jenis', (row) => offlineKindLabel(row.offlineKind)),
  text('date', 'Tanggal', (row) => formatDate(row.startsAt)),
  text('start', 'Mulai', (row) => formatTime(row.startsAt)),
  text('end', 'Selesai', (row) => formatTime(row.endsAt)),
  {
    id: 'actions',
    header: 'Aksi',
    enableSorting: false,
    meta: { align: 'center' },
    cell: ({ row }) =>
      h(ActionCell, {
        viewLabel: 'Cetak',
        hideEdit: true,
        hideDelete: true,
        onView: () => void print([row.original]),
      }),
  },
]

function changePageSize(size: number) {
  pageSize.value = size
  page.value = 1
}
</script>

<template>
  <PageCard
    title="Score Sheet"
    class="print-body"
  >
    <template #actions>
      <Button
        :disabled="loading || printing || schedules.length === 0"
        @click="print(schedules)"
      >
        {{ printing ? 'Menyiapkan…' : 'Cetak semua' }}
      </Button>
    </template>

    <ServiceUnavailable
      v-if="listError"
      :message="listError"
      :retry="() => void refresh()"
    />
    <DataTable
      v-else
      mobile="cards"
      :columns="columns"
      :data="schedules"
      :page="page"
      :page-size="pageSize"
      :is-loading="loading"
      item-label="kelas"
      @update:page="page = $event"
      @update:page-size="changePageSize"
    >
      <template #empty>
        <DataTableEmpty message="Belum ada ujian offline." />
      </template>
    </DataTable>

    <template #dialogs>
      <div
        v-if="printList.length > 0"
        class="print-only"
      >
        <div class="print-stack">
          <ScoreSheet
            v-for="sheet in printList"
            :key="sheet.schedule.scheduleId"
            :subject="sheet.schedule.subjectName ?? '-'"
            :classroom="sheet.schedule.classroomName ?? '-'"
            :kind="offlineKindLabel(sheet.schedule.offlineKind)"
            :max-score="sheet.schedule.maxScore"
            :exam-type="sheet.schedule.examType"
            :semester-id="sheet.schedule.semesterId"
            :date="formatDate(sheet.schedule.startsAt, 'weekdayLong')"
            :starts-at="sheet.schedule.startsAt"
            :ends-at="sheet.schedule.endsAt"
            :students="sheet.students"
            stacked
          />
        </div>
      </div>
    </template>
  </PageCard>
</template>
