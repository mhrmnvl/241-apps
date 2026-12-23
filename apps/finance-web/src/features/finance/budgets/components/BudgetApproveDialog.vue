<script setup lang="ts">
import { ConfirmDialog } from '@mts241alikhlash/ui'

defineProps<{
  open: boolean
  planName?: string | null
  submitting: boolean
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  confirm: []
}>()
</script>

<template>
  <ConfirmDialog
    :open="open"
    title="Setujui Rencana Anggaran RAPBM?"
    :description="`Rencana anggaran ${planName} akan diaktifkan. Rencana berstatus Disetujui sebelumnya pada tahun ajaran yang sama akan otomatis berstatus Digantikan (SUPERSEDED).`"
    :confirm-label="submitting ? 'Menyetujui...' : 'Setujui & Aktifkan'"
    :busy="submitting"
    data-testid="confirm-approve-budget-button"
    @update:open="(val) => emit('update:open', val)"
    @confirm="emit('confirm')"
  />
</template>
