<script setup lang="ts">
import type { DataTableColumnDef } from '@mts241alikhlash/ui'
import { computed } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { BookOpen } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { DataTable, PageCard, ServiceUnavailable } from '@mts241alikhlash/ui'
import {
  Empty,
  EmptyDescription,
  EmptyHeader,
  EmptyMedia,
  EmptyTitle,
} from '@mts241alikhlash/ui/empty'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import { formatEntityName } from '@mts241alikhlash/web-shared/utils/utils'
import { subjectApi } from '../api/subjectApi'
import type { MySubjectAssignment } from '../types'
import { queryKeys } from '@/shared/queryKeys'

const { can } = useRoleGuard()
const canReadOwn = computed(() => can('classrooms.read-own'))

const query = useQuery({
  queryKey: queryKeys.myClassroom,
  queryFn: () => subjectApi.getMyClassroom(),
  enabled: canReadOwn,
})

const classroomCode = computed(() => query.data.value?.classroom.code ?? null)

const sortedItems = computed(() =>
  [...(query.data.value?.subjects ?? [])].sort((a, b) =>
    (a.subject?.name ?? '').localeCompare(b.subject?.name ?? '', 'id'),
  ),
)

const columns: DataTableColumnDef<MySubjectAssignment>[] = [
  {
    id: 'subject',
    header: 'Mata Pelajaran',
    accessorFn: (row) => row.subject?.name ?? '',
    meta: { align: 'left' },
    cell: ({ row }) => row.original.subject?.name ?? '-',
  },
  {
    id: 'code',
    header: 'Kode',
    meta: { align: 'center' },
    cell: ({ row }) => row.original.subject?.code ?? '-',
  },
  {
    id: 'employee',
    header: 'Guru Pengampu',
    meta: { align: 'left' },
    cell: ({ row }) => {
      const name = row.original.employee?.user?.profile?.name
      return name ? formatEntityName(name) : '-'
    },
  },
]
</script>

<template>
  <PageCard title="Mata Pelajaran Saya">
    <div
      v-if="query.isPending.value && canReadOwn"
      class="space-y-4"
    >
      <div class="space-y-2">
        <Skeleton
          v-for="i in 8"
          :key="i"
          class="h-9 w-full"
        />
      </div>
    </div>

    <ServiceUnavailable
      v-else-if="query.isError.value"
      subject="Mata pelajaran"
      message="Terjadi kesalahan saat mengambil mata pelajaran kelas Anda."
      :retry="() => void query.refetch()"
      :is-retrying="query.isFetching.value"
    />

    <Empty v-else-if="!classroomCode">
      <EmptyHeader>
        <EmptyTitle>Belum terdaftar di kelas</EmptyTitle>
        <EmptyDescription>
          Anda belum terdaftar di kelas pada semester ini. Mata pelajaran akan
          muncul setelah Anda terdaftar di sebuah kelas.
        </EmptyDescription>
      </EmptyHeader>
    </Empty>

    <Empty v-else-if="sortedItems.length === 0">
      <EmptyHeader>
        <EmptyMedia variant="icon">
          <BookOpen class="size-5" />
        </EmptyMedia>
        <EmptyTitle>
          Belum ada mata pelajaran untuk kelas {{ classroomCode }}.
        </EmptyTitle>
        <EmptyDescription>
          Penugasan mengajar belum diatur oleh sekolah untuk semester ini.
        </EmptyDescription>
      </EmptyHeader>
    </Empty>

    <DataTable
      v-else
      mobile="cards"
      :columns="columns"
      :data="sortedItems"
      :total-items="sortedItems.length"
      filter-column="subject"
      filter-placeholder="Cari mata pelajaran..."
      item-label="mata pelajaran"
      hide-per-page
      hide-pagination
    />
  </PageCard>
</template>
