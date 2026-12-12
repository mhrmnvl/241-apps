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
import type { LateDocumentRowDto } from '../types'

const props = defineProps<{
  row: LateDocumentRowDto | null
  saving: boolean
}>()

const emit = defineEmits<{
  close: []
  approve: []
  reject: [note: string]
  openFile: []
}>()

const id = useId()
const reason = ref('')
const reasonError = ref('')

watch(
  () => props.row,
  () => {
    reason.value = ''
    reasonError.value = ''
  },
)

function handleReject(): void {
  const note = reason.value.trim()
  if (!note) {
    reasonError.value = 'Alasan wajib diisi'
    return
  }
  emit('reject', note)
}
</script>

<template>
  <Dialog
    :open="Boolean(row)"
    @update:open="(open) => !open && emit('close')"
  >
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>Periksa {{ row?.documentTypeName }}</DialogTitle>
        <DialogDescription>
          {{ row?.applicantName }} · {{ row?.registrationNumber }}
        </DialogDescription>
      </DialogHeader>
      <div class="dialog-body min-h-0 flex-1 space-y-4 overflow-y-auto">
        <Button
          type="button"
          variant="outline"
          data-test="open-file"
          @click="emit('openFile')"
        >
          Lihat berkas
        </Button>
        <FloatingLabelField
          label="Alasan penolakan"
          :for="`${id}-reason`"
          :error="reasonError"
          floating
        >
          <Textarea
            :id="`${id}-reason`"
            v-model="reason"
            rows="3"
            maxlength="500"
            placeholder=" "
          />
        </FloatingLabelField>
      </div>
      <DialogFooter
        standard
        class="justify-between"
      >
        <Button
          type="button"
          variant="destructive"
          data-test="reject"
          :disabled="saving"
          @click="handleReject"
        >
          Tolak
        </Button>
        <Button
          type="button"
          data-test="approve"
          :disabled="saving"
          @click="emit('approve')"
        >
          Setujui
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
