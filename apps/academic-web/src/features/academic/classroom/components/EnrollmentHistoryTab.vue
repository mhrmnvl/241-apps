<script setup lang="ts">
import { computed } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { History } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { ServiceUnavailable } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from '@mts241alikhlash/ui/table'
import {
  isServiceUnavailable,
  serviceUnavailableMessage,
} from '@mts241alikhlash/web-shared/utils/service-error'
import { studentEnrollmentApi } from '../api/studentEnrollmentApi'
import { enrollmentOutcome } from '../logic/enrollmentOutcome'

const props = defineProps<{
  studentId?: string
}>()

const { can } = useRoleGuard()
const canRead = computed(
  () => can('enrollments.read') && Boolean(props.studentId),
)

const query = useQuery({
  queryKey: computed(() => ['academic', 'enrollment-history', props.studentId]),
  queryFn: () => studentEnrollmentApi.list({ studentId: props.studentId }),
  enabled: canRead,
})

const enrollments = computed(() => query.data.value ?? [])
const outage = computed(() => {
  const err = query.error.value
  return err && isServiceUnavailable(err)
    ? serviceUnavailableMessage(err)
    : null
})

function semesterLabel(name?: string) {
  if (name === 'ODD') return 'Ganjil'
  if (name === 'EVEN') return 'Genap'
  return name ?? ''
}

function formatDate(value?: string | null) {
  if (!value) return '-'
  const date = new Date(value)
  if (Number.isNaN(date.getTime())) return value
  return new Intl.DateTimeFormat('id-ID', {
    day: 'numeric',
    month: 'short',
    year: 'numeric',
  }).format(date)
}
</script>

<template>
  <div class="py-4">
    <div
      v-if="query.isPending.value && canRead"
      class="space-y-2"
    >
      <Skeleton class="h-9 w-full" />
      <Skeleton class="h-9 w-full" />
      <Skeleton class="h-9 w-full" />
    </div>

    <ServiceUnavailable
      v-else-if="outage"
      :message="outage"
      subject="Riwayat kelas"
      :retry="() => void query.refetch()"
    />

    <div
      v-else-if="enrollments.length === 0"
      class="flex flex-col items-center gap-2 py-12 text-center text-muted-foreground"
    >
      <History class="size-8 opacity-40" />
      <p class="text-sm font-medium text-foreground">Belum ada riwayat kelas</p>
      <p class="max-w-sm text-xs">
        Riwayat muncul setelah siswa didaftarkan ke sebuah kelas.
      </p>
    </div>

    <div
      v-else
      class="overflow-x-auto rounded-xl border bg-background shadow-xs"
    >
      <Table class="min-w-[640px]">
        <TableHeader>
          <TableRow>
            <TableHead class="w-[140px] text-xs">Tahun Ajaran</TableHead>
            <TableHead class="w-[110px] text-xs">Kelas</TableHead>
            <TableHead class="w-[140px] text-center text-xs">Status</TableHead>
            <TableHead class="w-[120px] text-center text-xs"
              >Berakhir</TableHead
            >
            <TableHead class="text-xs">Catatan</TableHead>
          </TableRow>
        </TableHeader>
        <TableBody>
          <TableRow
            v-for="row in enrollments"
            :key="row.id"
            class="hover:bg-muted/30"
          >
            <TableCell class="py-2 text-xs">
              {{ row.semester?.academicYear?.name ?? '-' }}
              <span class="block text-xs text-muted-foreground">
                {{ semesterLabel(row.semester?.type?.name) }}
              </span>
            </TableCell>
            <TableCell class="py-2 text-xs">
              {{ row.classroom?.displayName ?? '-' }}
            </TableCell>
            <TableCell class="py-2 text-center">
              <Badge :variant="enrollmentOutcome(row.status).variant">
                {{ enrollmentOutcome(row.status).label }}
              </Badge>
            </TableCell>
            <TableCell class="py-2 text-center text-xs text-muted-foreground">
              {{ formatDate(row.endedAt) }}
            </TableCell>
            <TableCell class="py-2 text-xs">
              <span
                v-if="row.note"
                :class="
                  enrollmentOutcome(row.status).noteIsAReason
                    ? 'text-destructive'
                    : 'text-muted-foreground'
                "
              >
                {{ row.note }}
              </span>
              <span
                v-else
                class="text-muted-foreground/50"
              >
                -
              </span>
            </TableCell>
          </TableRow>
        </TableBody>
      </Table>
    </div>
  </div>
</template>
