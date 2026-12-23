<script setup lang="ts">
import { ConfirmDialog } from '@mts241alikhlash/ui'

defineProps<{
  subjectName?: string
  sending: boolean
}>()

const open = defineModel<boolean>('open', { required: true })
const emit = defineEmits<{ confirm: [] }>()
</script>

<template>
  <ConfirmDialog
    :open="open"
    title="Kirim nilai ke wali kelas?"
    :description="`Nilai ${subjectName} saat ini akan dipakai wali kelas untuk nilai akhir, legger, dan rapor. Perubahan setelah ini baru terlihat oleh wali kelas setelah Anda mengirim lagi.`"
    :confirm-label="sending ? 'Mengirim...' : 'Ya, Kirim'"
    :busy="sending"
    @update:open="open = $event"
    @confirm="emit('confirm')"
  />
</template>
