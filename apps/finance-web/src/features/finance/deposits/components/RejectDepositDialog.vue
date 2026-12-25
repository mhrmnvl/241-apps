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
import type { CashierDepositItem } from '../../shared/types'

defineProps<{
  target: CashierDepositItem | null
  errorMessage: string | null
  submitting: boolean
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
      data-testid="reject-deposit-dialog"
      @open-auto-focus.prevent
    >
      <DialogHeader standard>
        <DialogTitle>
          Tolak Setoran{{ target ? ` (${target.depositNumber})` : '' }}
        </DialogTitle>
        <DialogDescription>
          Dokumen penerimaan tunai dalam setoran ini akan dilepaskan agar staf
          TU Keuangan dapat merevisi atau menyetor ulang.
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
          <Label for="reject-deposit-reason">Alasan Penolakan</Label>
          <Textarea
            id="reject-deposit-reason"
            v-model="rejectionReason"
            name="rejectionReason"
            rows="3"
            placeholder="Contoh: Jumlah uang fisik kurang Rp 50.000"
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
          data-testid="confirm-reject-deposit-button"
          @click="emit('confirm')"
        >
          {{ submitting ? 'Memproses...' : 'Tolak Setoran' }}
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
