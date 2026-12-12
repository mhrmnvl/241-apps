<script setup lang="ts">
import { ref, watch } from 'vue'
import { FileDropzone } from '@mts241alikhlash/ui'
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
import { validateProofFileSelection } from '../../shared/schemas/proofSchema'
import type { StudentPaymentItem } from '../../shared/types'

const props = defineProps<{
  open: boolean
  payment: StudentPaymentItem | null
  submitting?: boolean
  errorMessage?: string | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [payload: { id: string; file: File }]
}>()

const proofFile = ref<File | null>(null)
const proofError = ref<string | null>(null)

watch(
  () => props.open,
  (isOpen) => {
    if (!isOpen) return
    proofFile.value = null
    proofError.value = null
  },
)

function handleProofChange(event: Event) {
  const input = event.target as HTMLInputElement
  const selected = input.files?.[0]
  input.value = ''
  if (!selected) return
  const validationError = validateProofFileSelection(selected)
  if (validationError) {
    proofError.value = validationError
    proofFile.value = null
    return
  }
  proofError.value = null
  proofFile.value = selected
}

function clearProof() {
  proofFile.value = null
  proofError.value = null
}

function submitProof() {
  if (!props.payment) return
  if (!proofFile.value) {
    proofError.value = 'Pilih berkas bukti pembayaran terlebih dahulu.'
    return
  }
  emit('submit', { id: props.payment.id, file: proofFile.value })
}
</script>

<template>
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent
      size="md"
      data-testid="payment-proof-upload-dialog"
    >
      <DialogHeader standard>
        <DialogTitle>
          Unggah Bukti{{ payment ? ` (${payment.receiptNumber})` : '' }}
        </DialogTitle>
        <DialogDescription>
          Unggah atau ganti berkas bukti pembayaran berformat PDF, JPG, atau PNG
          maksimal 5 MB.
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

        <FileDropzone
          accept=".pdf,.jpg,.jpeg,.png"
          hint="Format PDF, JPG, atau PNG (maks. 5 MB)"
          :file-name="
            proofFile?.name ?? payment?.proofFile?.originalName ?? null
          "
          :clearable="Boolean(proofFile)"
          :invalid="Boolean(proofError)"
          :disabled="submitting"
          aria-label="Unggah berkas bukti pembayaran"
          @change="handleProofChange"
          @clear="clearProof"
        />

        <p
          v-if="proofError"
          role="alert"
          class="text-control text-destructive"
        >
          {{ proofError }}
        </p>
      </DialogBody>

      <DialogFooter
        standard
        class="justify-between"
      >
        <Button
          type="button"
          variant="outline"
          :disabled="submitting"
          @click="emit('update:open', false)"
        >
          Batal
        </Button>
        <Button
          type="button"
          :disabled="submitting"
          data-testid="submit-payment-proof-button"
          @click="submitProof"
        >
          {{ submitting ? 'Mengunggah...' : 'Unggah Bukti' }}
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
