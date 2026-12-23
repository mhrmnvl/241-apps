<script setup lang="ts">
import { FilterDialog } from '@mts241alikhlash/ui'
import SavingsCardDetailDialog from './SavingsCardDetailDialog.vue'
import SavingsRecapFilterFields from './SavingsRecapFilterFields.vue'

defineProps<{
  selectedUserId: string | null
}>()

const filterOpen = defineModel<boolean>('filterOpen', { required: true })
const cardDialogOpen = defineModel<boolean>('cardDialogOpen', {
  required: true,
})
const asOfDate = defineModel<string>('asOfDate', { required: true })
const activeStatus = defineModel<'ALL' | 'ACTIVE' | 'INACTIVE'>(
  'activeStatus',
  { required: true },
)

const emit = defineEmits<{
  reset: []
}>()
</script>

<template>
  <FilterDialog
    v-model:open="filterOpen"
    title="Filter Rekap Tabungan"
    description="Saring rekap tabungan berdasarkan tanggal posisi dan status rekening."
    @reset="emit('reset')"
  >
    <SavingsRecapFilterFields
      v-model:as-of-date="asOfDate"
      v-model:active-status="activeStatus"
    />
  </FilterDialog>

  <SavingsCardDetailDialog
    v-model:open="cardDialogOpen"
    :user-id="selectedUserId"
    :as-of-date="asOfDate"
  />
</template>
