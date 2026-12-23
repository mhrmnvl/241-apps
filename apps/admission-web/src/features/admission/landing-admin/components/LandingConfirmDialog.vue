<script setup lang="ts">
import { ConfirmDialog } from '@mts241alikhlash/ui'

defineProps<{
  action: 'publish' | 'discard'
  busy: boolean
}>()

const open = defineModel<boolean>('open', { required: true })
const emit = defineEmits<{ confirm: [] }>()
</script>

<template>
  <ConfirmDialog
    v-model:open="open"
    :title="
      action === 'publish'
        ? 'Terbitkan halaman depan?'
        : 'Buang semua perubahan?'
    "
    :description="
      action === 'publish'
        ? 'Semua bagian yang sudah disimpan sebagai draf langsung tampil di halaman depan untuk pengunjung.'
        : 'Draf semua bagian dihapus dan halaman kembali ke isi yang sudah terbit.'
    "
    :confirm-label="
      action === 'publish' ? 'Terbitkan sekarang' : 'Buang sekarang'
    "
    :destructive="action === 'discard'"
    :busy="busy"
    @confirm="emit('confirm')"
  />
</template>
