<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import {
  Dialog,
  DialogBody,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@mts241alikhlash/ui/dialog'

defineProps<{
  open: boolean
  rejectedCount: number
  acting: boolean
}>()

const emit = defineEmits<{
  close: []
  confirm: []
}>()
</script>

<template>
  <Dialog
    :open="open"
    :busy="acting"
    @update:open="(next) => !next && emit('close')"
  >
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>Kirim hasil pemeriksaan?</DialogTitle>
        <DialogDescription>
          Konfirmasi pengiriman hasil pemeriksaan berkas ke pendaftar.
        </DialogDescription>
      </DialogHeader>
      <DialogBody
        data-test="send-confirm"
        class="text-control leading-relaxed"
      >
        Pendaftar diberi tahu satu kali dan keputusan berkas tidak bisa diubah
        lagi.
        <template v-if="rejectedCount > 0">
          {{ rejectedCount }} berkas ditolak, formulir dikembalikan ke
          pendaftar.
        </template>
        <template v-else>
          Semua berkas disetujui; pendaftaran terverifikasi otomatis setelah
          pembayaran terverifikasi.
        </template>
      </DialogBody>
      <DialogFooter
        standard
        class="justify-between"
      >
        <Button
          type="button"
          variant="outline"
          :disabled="acting"
          @click="emit('close')"
        >
          Batal
        </Button>
        <Button
          type="button"
          data-test="confirm-send"
          :disabled="acting"
          @click="emit('confirm')"
        >
          {{ acting ? 'Mengirim…' : 'Kirim hasil' }}
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
