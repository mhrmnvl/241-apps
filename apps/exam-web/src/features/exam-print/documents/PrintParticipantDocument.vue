<script setup lang="ts">
import { PAGINATION } from '@mts241alikhlash/web-shared/constants/pagination'
import { computed, ref, watch } from 'vue'
import { DataTable, DataTableEmpty, SearchInput } from '@mts241alikhlash/ui'
import ExamCard from '@/features/exam-room/components/ExamCard.vue'
import ExamSeatCard from '@/features/exam-room/components/ExamSeatCard.vue'
import {
  buildPrintParticipantColumns,
  type PrintParticipantRow,
} from '../components/printParticipantColumns'
import type { PrintPackRoom } from '../types'
import PrintParticipantPreviewDialog from './PrintParticipantPreviewDialog.vue'

const props = withDefaults(
  defineProps<{
    kind: 'card' | 'seat'
    rooms: PrintPackRoom[]
    tableRooms?: PrintPackRoom[]
    showTable?: boolean
  }>(),
  {
    tableRooms: undefined,
    showTable: true,
  },
)

const emit = defineEmits<{ printOne: [studentId: string] }>()
defineOptions({ inheritAttrs: false })

const PER_PAGE = 8
const search = ref('')
const page = ref(1)
const pageSize = ref(PAGINATION.DEFAULT_PAGE_SIZE)
const preview = ref<PrintParticipantRow | null>(null)
const previewOpen = ref(false)

const printedSheets = computed(() =>
  props.rooms.flatMap((room) => {
    const sheets: (typeof room.students)[] = []
    for (let i = 0; i < room.students.length; i += PER_PAGE) {
      sheets.push(room.students.slice(i, i + PER_PAGE))
    }
    return sheets.map((students, index) => ({
      key: `${room.id}-${index}`,
      room,
      students,
    }))
  }),
)

const unit = computed(() => (props.kind === 'card' ? 'peserta' : 'meja'))

const rows = computed<PrintParticipantRow[]>(() =>
  (props.tableRooms ?? props.rooms).flatMap((room) =>
    room.students.map((student) => ({
      studentId: student.studentId,
      seatNumber: student.seatNumber,
      name: student.name ?? null,
      classroomName: student.classroomName ?? null,
      nis: student.nis ?? null,
      participantNumber: student.participantNumber ?? null,
      roomCode: room.code,
      roomName: room.name,
      password: student.credential?.password ?? null,
    })),
  ),
)

const filtered = computed(() => {
  const keyword = search.value.trim().toLocaleLowerCase('id')
  if (keyword === '') return rows.value
  return rows.value.filter((row) =>
    [
      row.name ?? '',
      row.classroomName ?? '',
      row.participantNumber ?? '',
      row.roomCode,
      row.roomName,
    ].some((value) => value.toLocaleLowerCase('id').includes(keyword)),
  )
})

const columns = computed(() =>
  buildPrintParticipantColumns({
    kind: props.kind,
    onPreview: (row) => {
      preview.value = row
      previewOpen.value = true
    },
  }),
)

function changePageSize(size: number) {
  pageSize.value = size
  page.value = 1
}

function printOne() {
  if (preview.value === null) return
  const studentId = preview.value.studentId
  previewOpen.value = false
  emit('printOne', studentId)
}

watch([search, () => props.tableRooms], () => {
  page.value = 1
})
watch(filtered, () => {
  const lastPage = Math.max(
    1,
    Math.ceil(filtered.value.length / pageSize.value),
  )
  if (page.value > lastPage) page.value = lastPage
})
</script>

<template>
  <div class="print-body space-y-4">
    <DataTable
      v-if="showTable"
      class="print:hidden"
      mobile="cards"
      :columns="columns"
      :data="filtered"
      :page="page"
      :page-size="pageSize"
      :item-label="unit"
      @update:page="page = $event"
      @update:page-size="changePageSize"
    >
      <template #header-right>
        <SearchInput
          v-model="search"
          class="sm:w-48"
          label="Cari peserta"
        />
      </template>
      <template #mobile-toolbar>
        <SearchInput
          v-model="search"
          label="Cari peserta"
          class="w-full"
        />
      </template>
      <template #empty>
        <DataTableEmpty
          :message="
            search
              ? 'Tidak ada peserta yang cocok dengan pencarian.'
              : `Belum ada ${unit} pada ruangan ini.`
          "
        />
      </template>
    </DataTable>

    <div class="print-only">
      <section
        v-for="sheet in printedSheets"
        :key="sheet.key"
        class="print-room"
      >
        <div class="print-sheet card-sheet">
          <template v-if="kind === 'card'">
            <ExamCard
              v-for="student in sheet.students"
              :key="student.studentId"
              :name="student.name ?? 'Siswa tidak ditemukan'"
              :class-name="student.classroomName ?? null"
              :nis="student.nis ?? null"
              :participant-number="student.participantNumber ?? null"
              :room-code="sheet.room.code"
              :password="student.credential?.password ?? null"
            />
          </template>
          <template v-else>
            <ExamSeatCard
              v-for="student in sheet.students"
              :key="`seat-${student.studentId}`"
              :seat-number="student.seatNumber"
              :participant-number="student.participantNumber ?? null"
              :name="student.name ?? 'Siswa tidak ditemukan'"
              :class-name="student.classroomName ?? null"
              :room-code="sheet.room.code"
            />
          </template>
        </div>
      </section>
    </div>

    <PrintParticipantPreviewDialog
      v-model:open="previewOpen"
      :kind="kind"
      :preview="preview"
      @print-one="printOne"
    />
  </div>
</template>
