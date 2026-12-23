<script setup lang="ts">
import { ConfirmDialog } from '@mts241alikhlash/ui'

defineProps<{
  open: boolean
  action: 'publish' | 'discard'
  busy: boolean
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  confirm: []
}>()
</script>

<template>
  <ConfirmDialog
    :open="open"
    :title="
      action === 'publish'
        ? 'Terbitkan profil madrasah?'
        : 'Buang semua perubahan draf?'
    "
    :description="
      action === 'publish'
        ? 'Semua konten draf yang sudah disimpan akan langsung tayang di halaman utama situs madrasah.'
        : 'Draf yang belum diterbitkan akan dihapus dan digantikan oleh versi terakhir yang sudah terbit.'
    "
    :confirm-label="
      action === 'publish' ? 'Terbitkan sekarang' : 'Buang sekarang'
    "
    :destructive="action === 'discard'"
    :busy="busy"
    data-test="confirm-profile-action"
    @update:open="emit('update:open', $event)"
    @confirm="emit('confirm')"
  />
</template>
