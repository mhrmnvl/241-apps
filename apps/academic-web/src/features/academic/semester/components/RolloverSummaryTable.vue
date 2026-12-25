<script setup lang="ts">
import { computed } from 'vue'
import { CheckCircle2 } from '@lucide/vue'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Badge } from '@mts241alikhlash/ui/badge'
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
    <Alert class="border-success/30 bg-success/10 text-success">
      <CheckCircle2 class="size-4 text-success" />
      <AlertDescription class="font-medium">
        Penyalinan berhasil! {{ totalCreated }} data disalin,
        {{ totalSkipped }} data dilewati.
      </AlertDescription>
    </Alert>

    <div class="overflow-hidden rounded-md border">
      <table class="w-full text-sm">
        <thead>
          <tr class="border-b bg-table-header">
            <th class="px-4 py-2 text-left font-medium text-muted-foreground">
              Entitas Data
            </th>
            <th class="px-4 py-2 text-center font-medium text-muted-foreground">
              Disalin
            </th>
            <th class="px-4 py-2 text-center font-medium text-muted-foreground">
              Dilewati
            </th>
          </tr>
        </thead>
        <tbody class="divide-y">
          <tr
            v-for="row in rows"
            :key="row.label"
            class="bg-background"
          >
            <td class="px-4 py-2 font-medium">{{ row.label }}</td>
            <td class="px-4 py-2 text-center">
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
            </td>
            <td class="px-4 py-2 text-center">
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
            </td>
          </tr>
        </tbody>
      </table>
    </div>
  </div>
</template>
