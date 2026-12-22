<script setup lang="ts">
import { ConfirmDialog } from '@mts241alikhlash/ui'

defineProps<{
  issueOpen: boolean
  deleteOpen: boolean
  subject: string
  issuing?: boolean
  deleting?: boolean
}>()

const emit = defineEmits<{
  'update:issueOpen': [value: boolean]
  'update:deleteOpen': [value: boolean]
  confirmIssue: []
  confirmDelete: []
}>()
</script>

<template>
  <ConfirmDialog
    :open="issueOpen"
    title="Terbitkan Surat Resmi?"
    description="Nomor surat resmi akan diberikan secara otomatis dan isi draf surat serta lampirannya tidak dapat diubah lagi setelah terbit."
    :confirm-label="issuing ? 'Menerbitkan...' : 'Ya, Terbitkan'"
    :busy="issuing"
    @update:open="emit('update:issueOpen', $event)"
    @confirm="emit('confirmIssue')"
  />

  <ConfirmDialog
    :open="deleteOpen"
    title="Hapus Draf Surat?"
    :description="`Draf “${subject}” akan dihapus permanen.`"
    :confirm-label="deleting ? 'Menghapus...' : 'Hapus Draf'"
    :busy="deleting"
    destructive
    @update:open="emit('update:deleteOpen', $event)"
    @confirm="emit('confirmDelete')"
  />
</template>
