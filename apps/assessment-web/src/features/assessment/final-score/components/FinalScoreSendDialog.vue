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

defineProps<{
  subjectName?: string
  sending: boolean
}>()

const open = defineModel<boolean>('open', { required: true })
const emit = defineEmits<{ confirm: [] }>()
</script>

<template>
  <AlertDialog
    :open="open"
    @update:open="open = $event"
  >
    <AlertDialogContent class="border bg-card ring-0">
      <AlertDialogHeader>
        <AlertDialogTitle>Kirim nilai ke wali kelas?</AlertDialogTitle>
        <AlertDialogDescription>
          Nilai {{ subjectName }} saat ini akan dipakai wali kelas untuk nilai
          akhir, legger, dan rapor. Perubahan setelah ini baru terlihat oleh
          wali kelas setelah Anda mengirim lagi.
        </AlertDialogDescription>
      </AlertDialogHeader>
      <AlertDialogFooter>
        <AlertDialogCancel :disabled="sending">Batal</AlertDialogCancel>
        <AlertDialogAction
          :disabled="sending"
          @click="emit('confirm')"
        >
          {{ sending ? 'Mengirim...' : 'Ya, Kirim' }}
        </AlertDialogAction>
      </AlertDialogFooter>
    </AlertDialogContent>
  </AlertDialog>
</template>
