<script setup lang="ts">
import { ConfirmDialog } from '@mts241alikhlash/ui'

defineProps<{
  open: boolean
  packTitle: string
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  confirm: []
}>()
</script>

<template>
  <ConfirmDialog
    :open="open"
    title="Hapus Paket Soal?"
    :description="`Paket “${packTitle}” beserta seluruh soalnya akan dihapus permanen dari browser ini.`"
    confirm-label="Hapus"
    destructive
    data-testid="confirm-delete-pack-btn"
    @update:open="emit('update:open', $event)"
    @confirm="emit('confirm')"
  />
</template>
