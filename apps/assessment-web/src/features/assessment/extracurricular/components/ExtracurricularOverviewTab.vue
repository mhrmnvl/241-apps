<script setup lang="ts">
import { computed } from 'vue'
import { Users } from '@lucide/vue'
import {
  DataTable,
  DataTableEmpty,
  type DataTableColumnDef,
} from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import type { ExtracurricularScore } from '../types'

interface MemberRow extends ExtracurricularScore {
  id: string
  no: number
}

const props = defineProps<{
  extracurricularName: string
  academicYearName: string
  semesterName: string
  members: ExtracurricularScore[]
  loading: boolean
  canManageMembers: boolean
}>()

const emit = defineEmits<{ manageMembers: [] }>()

function formatGender(value?: string | null): string {
  if (value === 'MALE') return 'L'
  if (value === 'FEMALE') return 'P'
  return '-'
}

const rows = computed<MemberRow[]>(() =>
  props.members.map((member, index) => ({
    ...member,
    id: member.enrollmentId,
    no: index + 1,
  })),
)

const columns: DataTableColumnDef<MemberRow>[] = [
  {
    id: 'no',
    header: 'No',
    size: 48,
    enableSorting: false,
    meta: { align: 'center', mobile: 'hide', fixed: true },
    cell: ({ row }) => String(row.original.no),
  },
  {
    id: 'studentName',
    header: 'Nama Siswa',
    meta: { align: 'left', strong: true, mobile: 'title' },
    cell: ({ row }) => row.original.studentName ?? '-',
  },
  {
    id: 'studentNis',
    header: 'NIS',
    size: 112,
    meta: { align: 'center', mobileLabel: 'NIS' },
    cell: ({ row }) => row.original.studentNis ?? '-',
  },
  {
    id: 'studentNisn',
    header: 'NISN',
    size: 128,
    meta: { align: 'center', mobileLabel: 'NISN' },
    cell: ({ row }) => row.original.studentNisn ?? '-',
  },
  {
    id: 'gender',
    header: 'L/P',
    size: 56,
    meta: { align: 'center', mobileLabel: 'L/P' },
    cell: ({ row }) => formatGender(row.original.studentGender),
  },
  {
    id: 'classroom',
    header: 'Kelas',
    size: 88,
    meta: { align: 'center', mobileLabel: 'Kelas' },
    cell: ({ row }) => row.original.classroomCode ?? '-',
  },
]
</script>

<template>
  <div class="space-y-4">
    <Card gap="none">
      <CardHeader standard>
        <CardTitle size="md">Rincian Ekstrakurikuler</CardTitle>
      </CardHeader>

      <CardContent variant="standard">
        <dl class="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
          <div>
            <dt class="text-[var(--text-label)] text-muted-foreground">
              Tahun Ajaran
            </dt>
            <dd class="mt-0.5">{{ academicYearName }}</dd>
          </div>

          <div>
            <dt class="text-[var(--text-label)] text-muted-foreground">
              Semester
            </dt>
            <dd class="mt-0.5">{{ semesterName }}</dd>
          </div>

          <div>
            <dt class="text-[var(--text-label)] text-muted-foreground">
              Ekstrakurikuler
            </dt>
            <dd class="mt-0.5 truncate">{{ extracurricularName }}</dd>
          </div>

          <div>
            <dt class="text-[var(--text-label)] text-muted-foreground">
              Jumlah Anggota
            </dt>
            <dd class="mt-0.5">{{ members.length }} siswa</dd>
          </div>
        </dl>
      </CardContent>
    </Card>

    <Card gap="none">
      <CardHeader standard>
        <CardTitle size="md">Daftar Anggota</CardTitle>
        <Button
          v-if="canManageMembers"
          variant="outline"
          @click="emit('manageMembers')"
        >
          <Users />
          Kelola Anggota
        </Button>
      </CardHeader>

      <CardContent variant="standard">
        <DataTable
          mobile="cards"
          :columns="columns"
          :data="rows"
          :is-loading="loading"
          item-label="anggota"
          hide-pagination
          :page-size="500"
        >
          <template #empty>
            <DataTableEmpty message="Belum ada anggota terdaftar." />
          </template>
        </DataTable>
      </CardContent>
    </Card>
  </div>
</template>
