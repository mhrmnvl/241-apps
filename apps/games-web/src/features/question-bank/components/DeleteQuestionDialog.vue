<script setup lang="ts">
import { ConfirmDialog } from '@mts241alikhlash/ui'

defineProps<{
  open: boolean
  promptPreview: string
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  confirm: []
}>()
</script>

<template>
  <ConfirmDialog
    :open="open"
    title="Hapus Soal Ini?"
    :description="`Soal “${promptPreview}” beserta gambarnya akan dihapus dari paket ini.`"
    confirm-label="Hapus Soal"
    destructive
    data-testid="confirm-delete-question-btn"
    @update:open="emit('update:open', $event)"
    @confirm="emit('confirm')"
  />
</template>
