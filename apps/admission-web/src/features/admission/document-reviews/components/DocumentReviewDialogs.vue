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
import type { ReviewDocumentSlotDto } from '../types'
import DocumentReviewSendDialog from './DocumentReviewSendDialog.vue'

const props = defineProps<{
  rejectSlot: ReviewDocumentSlotDto | null
  sendOpen: boolean
  noteOpen: boolean
  rejectedCount: number
  acting: boolean
}>()

const emit = defineEmits<{
  closeReject: []
  confirmReject: [note: string]
  closeSend: []
  confirmSend: []
  closeNote: []
  confirmNote: [dataNote: string]
}>()

const dialogId = useId()
const rejectNote = ref('')
const rejectError = ref('')
const dataNote = ref('')
const noteError = ref('')

watch(
  () => props.rejectSlot,
  () => {
    rejectNote.value = ''
    rejectError.value = ''
  },
)

watch(
  () => props.noteOpen,
  (open) => {
    if (open) {
      dataNote.value = ''
      noteError.value = ''
    }
  },
)

function submitReject(): void {
  const note = rejectNote.value.trim()
  if (!note) {
    rejectError.value = 'Alasan wajib diisi'
    return
  }
  emit('confirmReject', note)
}

function submitNote(): void {
  const note = dataNote.value.trim()
  if (!note) {
    noteError.value = 'Catatan wajib diisi'
    return
  }
  emit('confirmNote', note)
}
</script>

<template>
  <Dialog
    :open="Boolean(rejectSlot)"
    @update:open="(open) => !open && emit('closeReject')"
  >
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>Tolak {{ rejectSlot?.name }}</DialogTitle>
        <DialogDescription>
          Alasan disimpan dan dikirim ke pendaftar bersama hasil pemeriksaan.
        </DialogDescription>
      </DialogHeader>
      <form
        data-test="reject-form"
        class="flex flex-1 flex-col justify-between"
        @submit.prevent="submitReject"
      >
        <div class="dialog-body min-h-0 flex-1 space-y-4 overflow-y-auto">
          <FloatingLabelField
            label="Alasan Penolakan"
            :for="`${dialogId}-reject`"
            :error="rejectError"
            floating
          >
            <Textarea
              :id="`${dialogId}-reject`"
              v-model="rejectNote"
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
            variant="outline"
            :disabled="acting"
            @click="emit('closeReject')"
          >
            Batal
          </Button>
          <Button
            type="submit"
            variant="destructive"
            :disabled="acting"
          >
            {{ acting ? 'Menyimpan…' : 'Simpan' }}
          </Button>
        </DialogFooter>
      </form>
    </DialogContent>
  </Dialog>

  <DocumentReviewSendDialog
    :open="sendOpen"
    :rejected-count="rejectedCount"
    :acting="acting"
    @close="emit('closeSend')"
    @confirm="emit('confirmSend')"
  />

  <Dialog
    :open="noteOpen"
    @update:open="(open) => !open && emit('closeNote')"
  >
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>Minta Perbaikan Data</DialogTitle>
        <DialogDescription>
          Formulir dikembalikan ke pendaftar dengan catatan ini, bersama berkas
          yang ditolak.
        </DialogDescription>
      </DialogHeader>
      <form
        data-test="note-form"
        class="flex flex-1 flex-col justify-between"
        @submit.prevent="submitNote"
      >
        <div class="dialog-body min-h-0 flex-1 space-y-4 overflow-y-auto">
          <FloatingLabelField
            label="Catatan Perbaikan"
            :for="`${dialogId}-data-note`"
            :error="noteError"
            floating
          >
            <Textarea
              :id="`${dialogId}-data-note`"
              v-model="dataNote"
              rows="4"
              maxlength="2000"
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
            variant="outline"
            :disabled="acting"
            @click="emit('closeNote')"
          >
            Batal
          </Button>
          <Button
            type="submit"
            :disabled="acting"
          >
            {{ acting ? 'Mengirim…' : 'Kirim Permintaan' }}
          </Button>
        </DialogFooter>
      </form>
    </DialogContent>
  </Dialog>
</template>
