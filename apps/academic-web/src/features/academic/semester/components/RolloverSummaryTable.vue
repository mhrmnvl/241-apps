<script setup lang="ts">
import { computed } from 'vue'
import { CheckCircle2 } from '@lucide/vue'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Badge } from '@mts241alikhlash/ui/badge'
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from '@mts241alikhlash/ui/table'
import type { RolloverSummary, RolloverSummaryRow } from '../types'

const props = defineProps<{
  summary: RolloverSummary
}>()

const rows = computed<RolloverSummaryRow[]>(() => [
  {
    label: 'Kelas',
    created: props.summary.classrooms.created,
    skipped: props.summary.classrooms.skipped,
  },
  {
    label: 'Enrollment Siswa',
    created: props.summary.enrollments.created,
    skipped: props.summary.enrollments.skipped,
  },
  {
    label: 'Wali Kelas',
    created: props.summary.supervisors.created,
    skipped: props.summary.supervisors.skipped,
  },
  {
    label: 'Penugasan Guru',
    created: props.summary.teachingAssignments.created,
    skipped: props.summary.teachingAssignments.skipped,
  },
  {
    label: 'Jadwal',
    created: props.summary.schedules.created,
    skipped: props.summary.schedules.skipped,
  },
])

const totalCreated = computed(() =>
  rows.value.reduce((acc, row) => acc + row.created, 0),
)
const totalSkipped = computed(() =>
  rows.value.reduce((acc, row) => acc + row.skipped, 0),
)
</script>

<template>
  <div class="space-y-4">
    <Alert variant="success">
      <CheckCircle2 class="size-4 text-success" />
      <AlertDescription class="font-medium">
        Penyalinan berhasil! {{ totalCreated }} data disalin,
        {{ totalSkipped }} data dilewati.
      </AlertDescription>
    </Alert>

    <div class="overflow-hidden rounded-md border">
      <Table>
        <TableHeader>
          <TableRow>
            <TableHead> Entitas Data </TableHead>
            <TableHead class="text-center"> Disalin </TableHead>
            <TableHead class="text-center"> Dilewati </TableHead>
          </TableRow>
        </TableHeader>
        <TableBody>
          <TableRow
            v-for="row in rows"
            :key="row.label"
          >
            <TableCell class="font-medium">{{ row.label }}</TableCell>
            <TableCell class="text-center">
              <Badge
                v-if="row.created > 0"
                variant="success"
              >
                +{{ row.created }}
              </Badge>
              <span
                v-else
                class="font-medium text-muted-foreground"
              >
                0
              </span>
            </TableCell>
            <TableCell class="text-center">
              <Badge
                v-if="row.skipped > 0"
                variant="warning"
              >
                {{ row.skipped }}
              </Badge>
              <span
                v-else
                class="font-medium text-muted-foreground"
              >
                0
              </span>
            </TableCell>
          </TableRow>
        </TableBody>
      </Table>
    </div>
  </div>
</template>
