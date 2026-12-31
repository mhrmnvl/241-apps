<script setup lang="ts">
import { ConfirmDialog } from '@mts241alikhlash/ui'
import type { RolloverSuggestion } from '../logic/suggestRollover'
import type { Semester } from '../types'

defineProps<{
  confirmAction: Semester | null
  rolloverSuggestion: RolloverSuggestion | null
  isProcessing: boolean
  isRollingOver: boolean
}>()

const emit = defineEmits<{
  cancelConfirm: []
  acceptConfirm: []
  dismissSuggestion: []
  acceptSuggestion: []
}>()
</script>

<template>
  <ConfirmDialog
    :open="Boolean(confirmAction)"
    title="Aktifkan Semester?"
    :description="
      'Aktifkan semester ' +
      confirmAction?.type.name +
      ' ' +
      confirmAction?.academicYear.name +
      ' dan nonaktifkan semester yang sedang berjalan? Tahun ajarannya harus sudah aktif.'
    "
    :confirm-label="isProcessing ? 'Memproses...' : 'Ya, Lanjutkan'"
    :busy="isProcessing"
    @update:open="emit('cancelConfirm')"
    @confirm="emit('acceptConfirm')"
  />

  <ConfirmDialog
    :open="rolloverSuggestion !== null"
    title="Salin data dari semester sebelumnya?"
    :description="`Salin kelas, siswa, wali kelas, penugasan mengajar, KKM khusus kelas, dan jadwal dari ${rolloverSuggestion?.source.academicYear.name ?? ''} ${rolloverSuggestion?.source.type.name ?? ''}? Pengurus kelas dan anggota ekstrakurikuler perlu diisi ulang.`"
    :confirm-label="isRollingOver ? 'Menyalin...' : 'Ya, Salin'"
    cancel-label="Nanti Saja"
    :busy="isRollingOver"
    @update:open="emit('dismissSuggestion')"
    @confirm="emit('acceptSuggestion')"
  />
</template>
