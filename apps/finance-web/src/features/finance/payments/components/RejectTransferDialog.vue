<script setup lang="ts">
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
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
import type { TransferConfirmationItem } from '../../shared/types'

defineProps<{
  target: TransferConfirmationItem | null
  errorMessage?: string | null
  submitting?: boolean
}>()

const emit = defineEmits<{
  close: []
  confirm: []
}>()

const rejectionReason = defineModel<string>('rejectionReason', {
  required: true,
})
</script>

<template>
  <Dialog
    :open="target !== null"
    :busy="submitting"
    @update:open="(val) => val || emit('close')"
  >
    <DialogContent
      size="md"
      data-testid="reject-transfer-dialog"
      @open-auto-focus.prevent
    >
      <DialogHeader standard>
        <DialogTitle>
          Tolak Konfirmasi Transfer{{
            target ? ` (${target.confirmationNumber})` : ''
          }}
        </DialogTitle>
        <DialogDescription>
          Tuliskan alasan penolakan agar santri atau wali dapat mengirim ulang
          bukti yang sesuai.
        </DialogDescription>
      </DialogHeader>

      <DialogBody class="space-y-3">
        <Alert
          v-if="errorMessage"
          variant="destructive"
          role="alert"
        >
          <AlertDescription>{{ errorMessage }}</AlertDescription>
        </Alert>

        <div class="space-y-1.5">
          <Label for="reject-transfer-reason">Alasan Penolakan</Label>
          <Textarea
            id="reject-transfer-reason"
            v-model="rejectionReason"
            name="rejectionReason"
            rows="3"
            placeholder="Contoh: Mutasi belum masuk atau nominal berbeda"
            :disabled="submitting"
          />
        </div>
      </DialogBody>

      <DialogFooter
        standard
        class="justify-between"
      >
        <Button
          type="button"
          variant="outline"
          :disabled="submitting"
          @click="emit('close')"
        >
          Batal
        </Button>
        <Button
          type="button"
          variant="destructive"
          :disabled="submitting"
          data-testid="confirm-reject-transfer-button"
          @click="emit('confirm')"
        >
          {{ submitting ? 'Memproses...' : 'Tolak Transfer' }}
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
