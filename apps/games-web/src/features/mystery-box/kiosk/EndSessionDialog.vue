<script setup lang="ts">
import { ConfirmDialog } from '@mts241alikhlash/ui'

defineProps<{
  open: boolean
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  confirm: []
}>()

function accept() {
  emit('update:open', false)
  emit('confirm')
}
</script>

<template>
  <ConfirmDialog
    :open="open"
    title="Akhiri Sesi Sekarang?"
    description="Layar hasil akhir akan ditampilkan sesuai skor tim saat ini."
    confirm-label="Akhiri Sesi"
    cancel-label="Lanjut Main"
    @update:open="emit('update:open', $event)"
    @confirm="accept"
  />
</template>
