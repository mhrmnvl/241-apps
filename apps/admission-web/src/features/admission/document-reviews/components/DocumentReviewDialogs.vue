<script setup lang="ts">
import type { ReviewDocumentSlotDto } from '../types'
import DocumentReviewNoteDialog from './DocumentReviewNoteDialog.vue'
import DocumentReviewSendDialog from './DocumentReviewSendDialog.vue'

defineProps<{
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
</script>

<template>
  <DocumentReviewNoteDialog
    :open="Boolean(rejectSlot)"
    :title="`Tolak ${rejectSlot?.name ?? ''}`"
    description="Alasan disimpan dan dikirim ke pendaftar bersama hasil pemeriksaan."
    label="Alasan Penolakan"
    required-message="Alasan wajib diisi."
    :max-length="500"
    :rows="3"
    submit-label="Simpan"
    submitting-label="Menyimpan…"
    form-test-id="reject-form"
    destructive
    :acting="acting"
    @close="emit('closeReject')"
    @confirm="emit('confirmReject', $event)"
  />

  <DocumentReviewSendDialog
    :open="sendOpen"
    :rejected-count="rejectedCount"
    :acting="acting"
    @close="emit('closeSend')"
    @confirm="emit('confirmSend')"
  />

  <DocumentReviewNoteDialog
    :open="noteOpen"
    title="Minta Perbaikan Data"
    description="Formulir dikembalikan ke pendaftar dengan catatan ini, bersama berkas yang ditolak."
    label="Catatan Perbaikan"
    required-message="Catatan wajib diisi."
    :max-length="2000"
    :rows="4"
    submit-label="Kirim Permintaan"
    submitting-label="Mengirim…"
    form-test-id="note-form"
    :acting="acting"
    @close="emit('closeNote')"
    @confirm="emit('confirmNote', $event)"
  />
</template>
