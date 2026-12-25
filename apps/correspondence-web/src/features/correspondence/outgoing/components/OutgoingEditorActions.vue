<script setup lang="ts">
import { Copy, Download, Printer } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import type { OutgoingLetter } from '../types'

defineProps<{
  isNewMode: boolean
  isFrozen: boolean
  canCreate: boolean
  duplicating: boolean
  letter: OutgoingLetter | undefined
}>()

const emit = defineEmits<{
  print: []
  duplicate: []
  'download-archive': [letter: OutgoingLetter]
}>()
</script>

<template>
  <div class="flex flex-wrap items-center gap-2">
    <Button
      v-if="!isNewMode && letter?.archiveFileStorageKey"
      type="button"
      variant="outline"
      @click="letter && emit('download-archive', letter)"
    >
      <Download aria-hidden="true" />
      Unduh Arsip
    </Button>
    <Button
      v-if="!isNewMode && letter && letter.mode !== 'RESERVED_ONLY'"
      type="button"
      variant="outline"
      data-testid="open-print-view-button"
      @click="emit('print')"
    >
      <Printer aria-hidden="true" />
      Cetak A4
    </Button>
    <Button
      v-if="!isNewMode && letter && isFrozen && canCreate"
      type="button"
      variant="outline"
      :disabled="duplicating"
      @click="emit('duplicate')"
    >
      <Copy aria-hidden="true" />
      Duplikat ke Draf
    </Button>
  </div>
</template>
