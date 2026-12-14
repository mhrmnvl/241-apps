<script setup lang="ts">
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from '@mts241alikhlash/ui/alert-dialog'
import type { RolloverSuggestion } from '../logic/suggestRollover'
import type { Semester } from '../types'
import { formatSemesterTypeLabel } from './semesterColumns'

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
  <AlertDialog :open="Boolean(confirmAction)">
    <AlertDialogContent>
      <AlertDialogHeader>
        <AlertDialogTitle>
          {{
            confirmAction?.type === 'activate'
              ? 'Aktifkan Semester?'
              : 'Nonaktifkan Semester?'
          }}
        </AlertDialogTitle>
        <AlertDialogDescription>
          {{
            confirmAction?.type === 'activate'
              ? 'Mengaktifkan semester ini akan menonaktifkan semua semester lainnya. Tahun ajaran terkait harus sudah aktif. Lanjutkan?'
              : 'Apakah Anda yakin ingin menonaktifkan semester ini?'
          }}
        </AlertDialogDescription>
      </AlertDialogHeader>
      <AlertDialogFooter>
        <AlertDialogCancel
          :disabled="isProcessing"
          @click="emit('cancelConfirm')"
        >
          Batal
        </AlertDialogCancel>
        <AlertDialogAction
          :disabled="isProcessing"
          @click="emit('acceptConfirm')"
        >
          {{ isProcessing ? 'Memproses...' : 'Ya, Lanjutkan' }}
        </AlertDialogAction>
      </AlertDialogFooter>
    </AlertDialogContent>
  </AlertDialog>

  <AlertDialog :open="rolloverSuggestion !== null">
    <AlertDialogContent>
      <AlertDialogHeader>
        <AlertDialogTitle>
          Salin data dari semester sebelumnya?
        </AlertDialogTitle>
        <AlertDialogDescription>
          Semester yang baru diaktifkan belum punya data sama sekali. Salin
          kelas, siswa, wali kelas, penugasan mengajar, dan jadwal dari
          <strong>
            {{ rolloverSuggestion?.source.academicYear.name }}
            {{ formatSemesterTypeLabel(rolloverSuggestion?.source.type.name) }}
          </strong>
          ? Tanpa ini, layar yang mengikuti semester aktif akan tampak kosong.
        </AlertDialogDescription>
      </AlertDialogHeader>
      <AlertDialogFooter>
        <AlertDialogCancel
          :disabled="isRollingOver"
          @click="emit('dismissSuggestion')"
        >
          Nanti Saja
        </AlertDialogCancel>
        <AlertDialogAction
          :disabled="isRollingOver"
          @click="emit('acceptSuggestion')"
        >
          {{ isRollingOver ? 'Menyalin...' : 'Ya, Salin' }}
        </AlertDialogAction>
      </AlertDialogFooter>
    </AlertDialogContent>
  </AlertDialog>
</template>
