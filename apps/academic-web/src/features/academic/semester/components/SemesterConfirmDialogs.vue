<script setup lang="ts">
import { semesterLabel } from '@mts241alikhlash/web-shared/constants/labels'
import { ConfirmDialog } from '@mts241alikhlash/ui'
import type { RolloverSuggestion } from '../logic/suggestRollover'
import type { Semester } from '../types'

defineProps<{
  confirmAction: { type: 'activate' | 'deactivate'; item: Semester } | null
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
    :title="
      confirmAction?.type === 'activate'
        ? 'Aktifkan Semester?'
        : 'Nonaktifkan Semester?'
    "
    :description="
      confirmAction?.type === 'activate'
        ? 'Mengaktifkan semester ini akan menonaktifkan semua semester lainnya. Tahun ajaran terkait harus sudah aktif. Lanjutkan?'
        : 'Apakah Anda yakin ingin menonaktifkan semester ini?'
    "
    :confirm-label="isProcessing ? 'Memproses...' : 'Ya, Lanjutkan'"
    :busy="isProcessing"
    @update:open="emit('cancelConfirm')"
    @confirm="emit('acceptConfirm')"
  />

  <ConfirmDialog
    :open="rolloverSuggestion !== null"
    title="Salin data dari semester sebelumnya?"
    :description="`Semester yang baru diaktifkan belum punya data sama sekali. Salin kelas, siswa, wali kelas, penugasan mengajar, dan jadwal dari ${rolloverSuggestion?.source.academicYear.name ?? ''} ${semesterLabel(rolloverSuggestion?.source.type.name) ?? ''}? Tanpa ini, layar yang mengikuti semester aktif akan tampak kosong.`"
    :confirm-label="isRollingOver ? 'Menyalin...' : 'Ya, Salin'"
    cancel-label="Nanti Saja"
    :busy="isRollingOver"
    @update:open="emit('dismissSuggestion')"
    @confirm="emit('acceptSuggestion')"
  />
</template>
