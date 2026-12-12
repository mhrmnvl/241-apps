<script setup lang="ts">
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import type { ProcessSummary } from '../types'

defineProps<{
  syncPending: number
  processResult: ProcessSummary | null
  selectedCount: number
  maxProcess: number
  showSelectionBar: boolean
  acting: boolean
}>()

const emit = defineEmits<{
  retrySync: []
  openProcess: []
}>()
</script>

<template>
  <Alert
    v-if="syncPending > 0"
    variant="destructive"
    data-test="nis-sync-banner"
  >
    <AlertTitle>Sinkronisasi NIS Tertunda</AlertTitle>
    <AlertDescription class="flex flex-wrap items-center justify-between gap-3">
      <span>
        {{ syncPending }} santri belum diperbarui NIS-nya di layanan santri.
      </span>
      <Button
        variant="outline"
        size="sm"
        data-test="retry-nis-sync"
        :disabled="acting"
        @click="emit('retrySync')"
      >
        {{ acting ? 'Menyinkronkan…' : 'Sinkronkan ulang' }}
      </Button>
    </AlertDescription>
  </Alert>

  <div
    v-if="processResult"
    data-test="process-result"
    class="space-y-1 rounded-md border p-3 text-control"
  >
    <p class="font-medium">
      {{ processResult.enrolled }} diproses,
      {{ processResult.problems.length }} bermasalah.
    </p>
    <ul
      v-if="processResult.problems.length"
      class="list-disc pl-5 text-xs text-muted-foreground"
    >
      <li
        v-for="problem in processResult.problems"
        :key="`${problem.name}-${problem.reason}`"
      >
        {{ problem.name }}: {{ problem.reason }}
      </li>
    </ul>
  </div>

  <div
    v-if="showSelectionBar && selectedCount > 0"
    data-test="selection-bar"
    class="flex flex-wrap items-center justify-between gap-3 rounded-lg border bg-muted/20 p-3"
  >
    <div class="flex flex-wrap items-center gap-2">
      <span class="text-control font-medium">{{ selectedCount }} dipilih</span>
      <span
        v-if="selectedCount > maxProcess"
        class="text-control text-destructive"
      >
        Maksimal {{ maxProcess }} pendaftar sekali proses
      </span>
    </div>
    <Button
      data-test="open-process-btn"
      :disabled="acting || selectedCount > maxProcess"
      @click="emit('openProcess')"
    >
      Proses jadi santri
    </Button>
  </div>
</template>
