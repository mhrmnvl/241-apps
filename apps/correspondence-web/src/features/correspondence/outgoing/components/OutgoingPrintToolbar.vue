<script setup lang="ts">
import { Download, Printer } from '@lucide/vue'
import { BackButton } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import {
  OUTGOING_STATUS_LABELS,
  OUTGOING_STATUS_VARIANTS,
} from '../schemas/outgoingSchemas'
import type { OutgoingLetter } from '../types'

defineProps<{
  letter: OutgoingLetter | undefined
}>()

const emit = defineEmits<{
  back: []
  print: []
  'download-archive': [letter: OutgoingLetter]
}>()
</script>

<template>
  <div
    class="no-print flex flex-wrap items-center justify-between gap-2 rounded-md border bg-card p-3"
  >
    <div class="flex min-w-0 items-center gap-2">
      <BackButton
        label="Kembali ke detail surat"
        @click="emit('back')"
      />
      <div class="min-w-0">
        <p class="truncate text-md font-semibold text-foreground">
          {{ letter?.subject || 'Cetak Surat Keluar' }}
        </p>
        <p class="text-control text-muted-foreground tabular-nums">
          {{ letter?.letterNumber || 'Draf (Belum Bernomor)' }}
        </p>
      </div>
      <Badge
        v-if="letter"
        :variant="OUTGOING_STATUS_VARIANTS[letter.status]"
      >
        {{ OUTGOING_STATUS_LABELS[letter.status] }}
      </Badge>
    </div>

    <div class="flex flex-wrap items-center gap-2">
      <Button
        v-if="letter?.archiveFileStorageKey"
        type="button"
        variant="outline"
        @click="letter && emit('download-archive', letter)"
      >
        <Download aria-hidden="true" />
        Unduh Berkas Arsip
      </Button>
      <Button
        v-if="letter && letter.mode === 'COMPOSED'"
        type="button"
        data-testid="print-trigger-button"
        @click="emit('print')"
      >
        <Printer aria-hidden="true" />
        Cetak / Simpan PDF
      </Button>
    </div>
  </div>

  <Alert
    v-if="letter && letter.mode === 'COMPOSED'"
    class="no-print"
  >
    <AlertTitle>Panduan Cetak Browser</AlertTitle>
    <AlertDescription>
      Aktifkan opsi <strong>Grafis latar belakang</strong> (<em
        >Background graphics</em
      >) pada dialog cetak browser agar kop surat, watermark, dan stempel tampil
      utuh pada kertas A4.
    </AlertDescription>
  </Alert>
</template>
