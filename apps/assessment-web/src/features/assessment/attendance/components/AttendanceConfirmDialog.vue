<script setup lang="ts">
import { ConfirmDialog } from '@mts241alikhlash/ui'
import type { AttendanceSummary } from '../constants/attendanceStatus'

defineProps<{
  summary: AttendanceSummary
  undecidedCount: number
}>()

const emit = defineEmits<{ confirm: [] }>()
const open = defineModel<boolean>('open', { required: true })
</script>

<template>
  <ConfirmDialog
    v-model:open="open"
    title="Simpan kehadiran?"
    :description="`Hadir ${summary.present}, terlambat ${summary.late}, izin ${summary.excused}, sakit ${summary.sick}, alpa ${summary.absent}. ${undecidedCount} siswa belum dipastikan dan akan disimpan apa adanya.`"
    confirm-label="Simpan"
    @confirm="emit('confirm')"
  />
</template>
