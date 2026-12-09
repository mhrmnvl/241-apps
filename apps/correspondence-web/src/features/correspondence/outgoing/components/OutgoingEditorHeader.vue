<script setup lang="ts">
import { Copy, Download, Printer } from '@lucide/vue'
import { BackButton } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import { CardHeader, CardTitle } from '@mts241alikhlash/ui/card'
import {
  OUTGOING_STATUS_LABELS,
  OUTGOING_STATUS_VARIANTS,
} from '../schemas/outgoingSchemas'
import type { OutgoingLetter } from '../types'

defineProps<{
  isNewMode: boolean
  isEditable: boolean
  isFrozen: boolean
  canCreate: boolean
  duplicating: boolean
  letter: OutgoingLetter | undefined
}>()

const emit = defineEmits<{
  back: []
  print: []
  duplicate: []
  'download-archive': [letter: OutgoingLetter]
}>()
</script>

<template>
  <CardHeader standard>
    <div class="flex min-w-0 items-center gap-2">
      <BackButton
        label="Kembali ke surat keluar"
        @click="emit('back')"
      />
      <CardTitle size="lg">
        {{
          isNewMode
            ? 'Buat Surat Keluar'
            : isEditable
              ? 'Ubah Surat Keluar'
              : 'Detail Surat Keluar'
        }}
      </CardTitle>
      <Badge
        v-if="!isNewMode && letter"
        :variant="OUTGOING_STATUS_VARIANTS[letter.status]"
      >
        {{ OUTGOING_STATUS_LABELS[letter.status] }}
      </Badge>
    </div>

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
  </CardHeader>
</template>
