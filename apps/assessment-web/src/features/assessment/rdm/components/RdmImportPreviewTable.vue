<script setup lang="ts">
import { computed } from 'vue'
import { AlertCircle, AlertTriangle } from '@lucide/vue'
import { refusalSentence } from '@mts241alikhlash/web-shared/utils/error-sentences'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Badge } from '@mts241alikhlash/ui/badge'
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from '@mts241alikhlash/ui/table'
import type { RdmImportPreviewDto } from '../types'

const props = defineProps<{
  preview: RdmImportPreviewDto
}>()

const refusals = computed(() => {
  const rowsByReason = new Map<string, string[]>()
  for (const { sheetName, row, refusal } of props.preview.refusedRows) {
    const reason = refusalSentence(refusal)
    const rows = rowsByReason.get(reason) ?? []
    rowsByReason.set(reason, [...rows, `${sheetName} baris ${row}`])
  }
  return [...rowsByReason]
})
</script>

<template>
  <Alert
    v-if="preview.classSubjectWarning"
    class="border-warning/30 bg-warning/10 text-warning"
  >
    <AlertTriangle />
    <AlertDescription class="text-warning">
      {{ refusalSentence(preview.classSubjectWarning) }}
    </AlertDescription>
  </Alert>

  <div
    v-if="preview.sheets.length === 0"
    class="rounded-md border bg-muted/30 p-3 text-control text-muted-foreground"
  >
    Tidak ada sheet berisi nilai yang dapat diimpor.
  </div>

  <div
    v-else
    class="rounded-md border overflow-hidden"
  >
    <Table>
      <TableHeader>
        <TableRow>
          <TableHead>Sheet</TableHead>
          <TableHead>Nama Penilaian</TableHead>
          <TableHead>Aksi</TableHead>
          <TableHead class="text-right">Nilai Ditulis</TableHead>
          <TableHead class="text-right">Tidak Berubah</TableHead>
        </TableRow>
      </TableHeader>
      <TableBody>
        <TableRow
          v-for="sheet in preview.sheets"
          :key="sheet.sheetName"
        >
          <TableCell class="font-medium">{{ sheet.sheetName }}</TableCell>
          <TableCell class="whitespace-normal">
            <div>{{ sheet.name }}</div>
            <div
              v-if="sheet.material"
              class="line-clamp-2 text-xs text-muted-foreground"
              :title="sheet.material"
            >
              {{ sheet.material }}
            </div>
          </TableCell>
          <TableCell>
            <Badge :variant="sheet.action === 'create' ? 'info' : 'secondary'">
              {{ sheet.action === 'create' ? 'Buat baru' : 'Perbarui' }}
            </Badge>
          </TableCell>
          <TableCell class="text-right">{{ sheet.scoresToWrite }}</TableCell>
          <TableCell class="text-right">{{ sheet.unchanged }}</TableCell>
        </TableRow>
      </TableBody>
    </Table>
  </div>

  <Alert
    v-if="refusals.length > 0"
    variant="destructive"
  >
    <AlertCircle />
    <AlertTitle>Impor belum bisa dilakukan</AlertTitle>
    <AlertDescription>
      <p
        v-for="[reason, rows] in refusals"
        :key="reason"
      >
        {{ reason }} {{ rows.join(', ') }}.
      </p>
      <p>Kosongkan nilai pada baris tersebut di file, lalu unggah lagi.</p>
    </AlertDescription>
  </Alert>

  <Alert
    v-if="preview.unmatchedRows.length > 0"
    class="border-warning/30 bg-warning/10 text-warning"
  >
    <AlertTriangle />
    <AlertTitle>Baris siswa tidak ditemukan</AlertTitle>
    <AlertDescription class="text-warning">
      {{
        preview.unmatchedRows
          .map((issue) => `${issue.sheetName} baris ${issue.row}`)
          .join(', ')
      }}
    </AlertDescription>
  </Alert>

  <Alert
    v-if="preview.invalidValues.length > 0"
    variant="destructive"
  >
    <AlertCircle />
    <AlertTitle>Nilai tidak valid (dilewati)</AlertTitle>
    <AlertDescription>
      {{
        preview.invalidValues
          .map((issue) => `${issue.sheetName} baris ${issue.row}`)
          .join(', ')
      }}
    </AlertDescription>
  </Alert>
</template>
