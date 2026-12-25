<script setup lang="ts">
import { ServiceUnavailable } from '@mts241alikhlash/ui'

defineProps<{
  canReadBills: boolean
  canReadSavings: boolean
  summaryError: boolean
  savingsError: boolean
}>()

const emit = defineEmits<{
  refetchSummary: []
  refetchSavings: []
}>()
</script>

<template>
  <ServiceUnavailable
    v-if="canReadBills && summaryError"
    data-testid="my-finance-summary-error-alert"
    subject="Ringkasan keuangan"
    message="Terjadi gangguan saat mengambil ringkasan tagihan Anda."
    :retry="() => emit('refetchSummary')"
  />

  <ServiceUnavailable
    v-if="canReadSavings && savingsError"
    data-testid="my-finance-savings-error-alert"
    subject="Data tabungan"
    message="Terjadi gangguan saat mengambil saldo dan mutasi tabungan Anda."
    :retry="() => emit('refetchSavings')"
  />
</template>
