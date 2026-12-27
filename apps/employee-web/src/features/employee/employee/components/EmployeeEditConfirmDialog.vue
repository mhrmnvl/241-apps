<script setup lang="ts">
import { ConfirmDialog } from '@mts241alikhlash/ui'

defineProps<{ open: boolean }>()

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
    title="Konfirmasi Perubahan"
    description="Apakah Anda yakin ingin menyimpan perubahan data pegawai ini?"
    confirm-label="Ya, Simpan"
    @update:open="emit('update:open', $event)"
    @confirm="accept"
  />
</template>
