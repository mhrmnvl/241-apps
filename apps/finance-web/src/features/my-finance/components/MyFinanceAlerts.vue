<script setup lang="ts">
import { RefreshCw } from '@lucide/vue'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'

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
  <Alert
    v-if="canReadBills && summaryError"
    variant="destructive"
    role="alert"
    class="shrink-0"
    data-testid="my-finance-summary-error-alert"
  >
    <AlertTitle>Gagal memuat ringkasan keuangan</AlertTitle>
    <AlertDescription class="flex flex-wrap items-center justify-between gap-2">
      <span>Terjadi gangguan saat mengambil ringkasan tagihan Anda.</span>
      <Button
        type="button"
        variant="outline"
        data-testid="my-finance-summary-retry"
        @click="emit('refetchSummary')"
      >
        <RefreshCw aria-hidden="true" />
        Muat Ulang
      </Button>
    </AlertDescription>
  </Alert>

  <Alert
    v-if="canReadSavings && savingsError"
    variant="destructive"
    role="alert"
    class="shrink-0"
    data-testid="my-finance-savings-error-alert"
  >
    <AlertTitle>Gagal memuat data tabungan</AlertTitle>
    <AlertDescription class="flex flex-wrap items-center justify-between gap-2">
      <span>
        Terjadi gangguan saat mengambil saldo dan mutasi tabungan Anda.
      </span>
      <Button
        type="button"
        variant="outline"
        data-testid="my-finance-savings-retry"
        @click="emit('refetchSavings')"
      >
        <RefreshCw aria-hidden="true" />
        Muat Ulang
      </Button>
    </AlertDescription>
  </Alert>
</template>
