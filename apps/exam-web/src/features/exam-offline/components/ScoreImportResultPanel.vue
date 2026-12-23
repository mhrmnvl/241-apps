<script setup lang="ts">
import { refusalSentence } from '@mts241alikhlash/web-shared/utils/error-sentences'
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from '@mts241alikhlash/ui/table'
import { SKIP_LABELS, type OfflineImportResult } from '../types'

defineProps<{
  result: OfflineImportResult
}>()
</script>

<template>
  <p
    class="text-control font-medium"
    role="status"
  >
    {{ result.saved }} nilai tersimpan.
  </p>
  <div
    v-if="result.rejected.length > 0"
    data-test="rejected"
    class="space-y-1"
    role="alert"
  >
    <p class="text-control font-medium text-destructive">
      {{ result.rejected.length }} baris ditolak
    </p>
    <Table>
      <TableHeader>
        <TableRow>
          <TableHead class="text-center">Baris</TableHead>
          <TableHead class="text-center">No. Peserta</TableHead>
          <TableHead>Alasan</TableHead>
        </TableRow>
      </TableHeader>
      <TableBody>
        <TableRow
          v-for="item in result.rejected"
          :key="item.row"
        >
          <TableCell class="text-center">
            {{ item.row }}
          </TableCell>
          <TableCell class="text-center">
            {{ item.participantNumber ?? '-' }}
          </TableCell>
          <TableCell class="whitespace-normal text-destructive">
            {{ refusalSentence(item.refusal) }}
          </TableCell>
        </TableRow>
      </TableBody>
    </Table>
  </div>
  <div
    v-if="result.skipped.length > 0"
    data-test="skipped"
    class="space-y-1"
  >
    <p class="text-control font-medium text-muted-foreground">
      {{ result.skipped.length }} baris dilewati
    </p>
    <ul class="space-y-0.5 text-control text-muted-foreground">
      <li
        v-for="item in result.skipped"
        :key="item.row"
      >
        Baris {{ item.row }}
        <template v-if="item.participantNumber">
          ({{ item.participantNumber }})
        </template>
        : {{ SKIP_LABELS[item.reason] }}
      </li>
    </ul>
  </div>
</template>
