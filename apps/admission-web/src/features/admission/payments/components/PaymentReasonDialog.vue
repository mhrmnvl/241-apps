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
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import { ref, useId, watch } from 'vue'
import type { PaymentQueueRowDto } from '../types'

const props = defineProps<{
  kind: 'reject' | 'cancel' | null
  row: PaymentQueueRowDto | null
  acting: boolean
}>()

const emit = defineEmits<{
  close: []
  confirm: [note: string]
}>()

const fieldId = useId()
const note = ref('')
const noteError = ref('')

watch(
  () => props.kind,
  (next) => {
    if (!next) return
    note.value = ''
    noteError.value = ''
  },
)

function submit(): void {
  const trimmed = note.value.trim()
  if (!trimmed) {
    noteError.value = 'Alasan wajib diisi.'
    return
  }
  emit('confirm', trimmed)
}
</script>

<template>
  <Dialog
    :open="kind !== null"
    @update:open="!$event && emit('close')"
  >
    <DialogContent
      v-if="kind && row"
      size="md"
    >
      <DialogHeader standard>
        <DialogTitle>
          {{
            kind === 'reject'
              ? 'Tolak Pembayaran'
              : 'Batalkan Verifikasi Pembayaran'
          }}
        </DialogTitle>
        <DialogDescription>
          {{ row.applicantName }} · {{ row.registrationNumber }}
        </DialogDescription>
      </DialogHeader>

      <div class="dialog-body">
        <FloatingLabelField
          label="Alasan"
          :for="fieldId"
          required
          :error="noteError || undefined"
          floating
        >
          <Textarea
            :id="fieldId"
            v-model="note"
            rows="3"
            maxlength="500"
            :disabled="acting"
          />
        </FloatingLabelField>
      </div>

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
          :disabled="acting"
          @click="submit"
        >
          {{ acting ? 'Memproses…' : 'Konfirmasi' }}
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
