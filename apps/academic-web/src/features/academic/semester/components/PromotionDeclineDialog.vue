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
import { Label } from '@mts241alikhlash/ui/label'
import { Textarea } from '@mts241alikhlash/ui/textarea'

defineProps<{
  open: boolean
  reason: string
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  'update:reason': [value: string]
  confirm: []
}>()
</script>

<template>
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>Alasan Penolakan</DialogTitle>
        <DialogDescription>
          Tuliskan alasan siswa tidak dinaikkan.
        </DialogDescription>
      </DialogHeader>

      <DialogBody class="space-y-3">
        <div class="space-y-1.5">
          <Label
            for="promotion-decline-reason"
            class="text-xs font-medium"
          >
            Alasan / Catatan
          </Label>
          <Textarea
            id="promotion-decline-reason"
            :model-value="reason"
            placeholder="Contoh: Nilai di bawah KKM, kehadiran kurang, dll."
            rows="3"
            class="resize-none"
            @update:model-value="emit('update:reason', String($event))"
          />
        </div>
      </DialogBody>

      <DialogFooter standard>
        <Button
          type="button"
          variant="outline"
          size="sm"
          @click="emit('update:open', false)"
        >
          Batal
        </Button>
        <Button
          type="button"
          variant="destructive"
          size="sm"
          :disabled="!reason.trim()"
          @click="emit('confirm')"
        >
          Konfirmasi Tolak
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
