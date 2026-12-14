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
import type { AttendanceSummary } from '../constants/attendanceStatus'

defineProps<{
  summary: AttendanceSummary
  undecidedCount: number
}>()

const emit = defineEmits<{ confirm: [] }>()
const open = defineModel<boolean>('open', { required: true })
</script>

<template>
  <AlertDialog v-model:open="open">
    <AlertDialogContent>
      <AlertDialogHeader>
        <AlertDialogTitle>Simpan kehadiran?</AlertDialogTitle>
        <AlertDialogDescription>
          Hadir {{ summary.present }}, terlambat {{ summary.late }}, izin
          {{ summary.excused }}, sakit {{ summary.sick }}, alpa
          {{ summary.absent }}. {{ undecidedCount }} siswa belum dipastikan dan
          akan disimpan apa adanya.
        </AlertDialogDescription>
      </AlertDialogHeader>
      <AlertDialogFooter>
        <AlertDialogCancel>Batal</AlertDialogCancel>
        <AlertDialogAction @click="emit('confirm')">Simpan</AlertDialogAction>
      </AlertDialogFooter>
    </AlertDialogContent>
  </AlertDialog>
</template>
