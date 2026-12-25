<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@mts241alikhlash/ui/dialog'

defineProps<{
  open: boolean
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
    <DialogContent
      data-test="lock-dialog"
      size="md"
    >
      <DialogHeader standard>
        <DialogTitle>Kunci NIS</DialogTitle>
        <DialogDescription>
          Setelah dikunci, NIS tahun ajaran ini tidak bisa disusun ulang dan
          pendaftar yang diterima kemudian mendapat nomor berikutnya. Ini tidak
          bisa dibatalkan.
        </DialogDescription>
      </DialogHeader>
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
          variant="destructive"
          data-test="confirm-nis-lock"
          :disabled="acting"
          @click="emit('confirm')"
        >
          {{ acting ? 'Mengunci…' : 'Kunci' }}
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
