<script setup lang="ts">
import { computed, h } from 'vue'
import {
  DataTable,
  DataTableEmpty,
  type DataTableColumnDef,
} from '@mts241alikhlash/ui'
import {
  Dialog,
  DialogBody,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from '@mts241alikhlash/ui/dialog'
import type { HomeroomAchievementDto, HomeroomStudentRow } from '../types'

interface AchievementTableRow extends HomeroomAchievementDto {
  id: string
  no: number
}

const props = defineProps<{
  student: HomeroomStudentRow | null
}>()

const open = defineModel<boolean>('open', { required: true })

const rows = computed<AchievementTableRow[]>(() =>
  (props.student?.achievements ?? []).map((ach, idx) => ({
    ...ach,
    id: `${props.student?.enrollmentId ?? 'ach'}-${idx}`,
    no: idx + 1,
  })),
)

const columns: DataTableColumnDef<AchievementTableRow>[] = [
  {
    id: 'no',
    header: 'No',
    size: 48,
    enableSorting: false,
    meta: { align: 'center', mobile: 'hide', fixed: true },
    cell: ({ row }) => String(row.original.no),
  },
  {
    id: 'name',
    header: 'Prestasi',
    meta: { align: 'left', strong: true, mobile: 'title' },
    cell: ({ row }) =>
      h('span', { class: 'whitespace-normal normal-nums' }, row.original.name),
  },
  {
    id: 'field',
    header: 'Bidang',
    meta: { align: 'center', mobileLabel: 'Bidang' },
    cell: ({ row }) => row.original.field?.trim() || '-',
  },
  {
    id: 'level',
    header: 'Tingkat',
    meta: { align: 'center', mobileLabel: 'Tingkat' },
    cell: ({ row }) => row.original.level?.trim() || '-',
  },
  {
    id: 'rank',
    header: 'Peringkat',
    meta: { align: 'center', mobileLabel: 'Peringkat' },
    cell: ({ row }) => row.original.rank?.trim() || '-',
  },
]
</script>

<template>
  <Dialog v-model:open="open">
    <DialogContent
      size="xl"
      class="sm:max-w-5xl"
      @open-auto-focus.prevent
    >
      <DialogHeader standard>
        <DialogTitle>Prestasi Siswa</DialogTitle>
        <DialogDescription v-if="student">
          {{ student.studentName ?? '-' }}
          <template v-if="student.studentNis">
            · {{ student.studentNis }}
          </template>
        </DialogDescription>
      </DialogHeader>

      <DialogBody>
        <DataTable
          mobile="cards"
          :columns="columns"
          :data="rows"
          item-label="prestasi"
          hide-pagination
          :page-size="500"
        >
          <template #empty>
            <DataTableEmpty message="Belum ada prestasi tercatat." />
          </template>
        </DataTable>
      </DialogBody>
    </DialogContent>
  </Dialog>
</template>
