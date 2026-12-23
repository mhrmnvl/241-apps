<script setup lang="ts">
import { AlertTriangle, CheckCircle2, Info } from '@lucide/vue'
import { refusalSentence } from '@mts241alikhlash/web-shared/utils/error-sentences'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from '@mts241alikhlash/ui/table'
import type { RdmFillResponseDto } from '../types'

defineProps<{
  result: RdmFillResponseDto
}>()
</script>

<template>
  <Alert>
    <CheckCircle2 class="size-4 text-success" />
    <AlertTitle>File RDM berhasil diisi</AlertTitle>
    <AlertDescription>File tersimpan: {{ result.fileName }}</AlertDescription>
  </Alert>

  <Alert
    v-if="result.summary.classSubjectWarning"
    class="border-warning/30 bg-warning/10 text-warning"
  >
    <AlertTriangle class="size-4" />
    <AlertDescription class="text-warning">
      {{ refusalSentence(result.summary.classSubjectWarning) }}
    </AlertDescription>
  </Alert>

  <div
    v-if="result.summary.sheets.length > 0"
    class="rounded-md border overflow-hidden"
  >
    <Table>
      <TableHeader>
        <TableRow>
          <TableHead>Sheet</TableHead>
          <TableHead>Penilaian</TableHead>
          <TableHead class="text-right">Nilai Terisi</TableHead>
        </TableRow>
      </TableHeader>
      <TableBody>
        <TableRow
          v-for="sheet in result.summary.sheets"
          :key="sheet.sheetName"
        >
          <TableCell class="font-medium">{{ sheet.sheetName }}</TableCell>
          <TableCell>{{ sheet.itemName }}</TableCell>
          <TableCell class="text-right">{{ sheet.written }}</TableCell>
        </TableRow>
      </TableBody>
    </Table>
  </div>

  <div
    v-if="
      result.summary.unmatchedRows.length > 0 ||
      result.summary.ambiguousRows.length > 0 ||
      result.summary.missingStudents.length > 0 ||
      result.summary.itemsNotSent.length > 0
    "
    class="space-y-2 rounded-md border bg-muted/30 p-3 text-control"
  >
    <p v-if="result.summary.unmatchedRows.length > 0">
      <span class="font-medium">Baris tidak cocok:</span>
      {{ result.summary.unmatchedRows.join(', ') }}
    </p>
    <p v-if="result.summary.ambiguousRows.length > 0">
      <span class="font-medium">Baris ganda/ambigu:</span>
      {{ result.summary.ambiguousRows.join(', ') }}
    </p>
    <p v-if="result.summary.missingStudents.length > 0">
      <span class="font-medium">Siswa tidak ada di file:</span>
      {{ result.summary.missingStudents.join(', ') }}
    </p>
    <p v-if="result.summary.itemsNotSent.length > 0">
      <span class="font-medium">Penilaian tidak dikirim:</span>
      {{ result.summary.itemsNotSent.map((item) => item.name).join(', ') }}
    </p>
  </div>

  <Alert>
    <Info class="size-4" />
    <AlertTitle>Langkah Upload ke RDM</AlertTitle>
    <AlertDescription class="space-y-1">
      <p>
        Upload file ini di RDM: Nilai Sumatif Lingkup Materi (atau Nilai SAS)
        &gt; Upload. TP/LM Ke diatur di RDM bila diperlukan.
      </p>
      <p v-if="result.summary.kind === 'sas'">
        Upload SAS ke RDM hanya berhasil sekali per kelas dan mapel. Pastikan
        nilai SAS sudah final sebelum upload; koreksi setelahnya diisi di
        halaman Nilai SAS di RDM.
      </p>
    </AlertDescription>
  </Alert>
</template>
