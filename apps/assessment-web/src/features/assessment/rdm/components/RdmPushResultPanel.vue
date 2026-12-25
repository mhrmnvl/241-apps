<script setup lang="ts">
import { AlertTriangle, CheckCircle2 } from '@lucide/vue'
import { refusalSentence } from '@mts241alikhlash/web-shared/utils/error-sentences'
import { DataTable, type DataTableColumnDef } from '@mts241alikhlash/ui'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import type { RdmPushDifferenceDto, RdmPushResponseDto } from '../types'
import { RDM_PUSH_STEP_LABELS } from '../utils/rdmDownload'

defineProps<{
  result: RdmPushResponseDto
}>()

const rdmDifferenceColumns: DataTableColumnDef<RdmPushDifferenceDto>[] = [
  { accessorKey: 'studentName', header: 'Nama' },
  {
    accessorKey: 'app',
    header: 'Aplikasi',
    cell: ({ row }) => row.original.app ?? '-',
  },
  { accessorKey: 'rdm', header: 'RDM' },
]

const stepLabel = (step: string | null | undefined) =>
  step ? (RDM_PUSH_STEP_LABELS[step] ?? step) : ''
</script>

<template>
  <Alert
    v-if="result.status === 'SUCCESS'"
    class="border-success/30 bg-success/10 text-success"
  >
    <CheckCircle2 class="size-4" />
    <AlertDescription class="text-success">
      Terkirim ke RDM: {{ result.written }} nilai
    </AlertDescription>
  </Alert>
  <Alert
    v-else
    variant="destructive"
  >
    <AlertTriangle class="size-4" />
    <AlertDescription>
      {{ stepLabel(result.step) }}:
      {{ result.refusal && refusalSentence(result.refusal) }}
    </AlertDescription>
  </Alert>
  <Alert
    v-if="result.unsentChanges"
    class="border-warning/30 bg-warning/10 text-warning"
  >
    <AlertTriangle class="size-4" />
    <AlertDescription class="text-warning">
      Ada perubahan nilai yang belum dikirim ke wali kelas; RDM berisi nilai
      yang terakhir dikirim.
    </AlertDescription>
  </Alert>
  <DataTable
    v-if="result.differences.length > 0"
    mobile="cards"
    :columns="rdmDifferenceColumns"
    :data="result.differences"
    hide-pagination
  />
</template>
