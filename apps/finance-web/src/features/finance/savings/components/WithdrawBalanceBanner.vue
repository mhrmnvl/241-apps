<script setup lang="ts">
import { ServiceUnavailable } from '@mts241alikhlash/ui'
import { formatRupiah } from '@mts241alikhlash/web-shared/utils/format'

defineProps<{
  currentBalance: number | null
  isError: boolean
  isPending: boolean
}>()

const emit = defineEmits<{
  retry: []
}>()
</script>

<template>
  <div
    class="rounded-md border bg-muted/30 px-3 py-2 text-control"
    data-testid="withdraw-current-balance"
  >
    <div
      v-if="currentBalance !== null"
      class="flex items-center justify-between gap-2"
    >
      <span class="text-muted-foreground">Saldo tersedia</span>
      <span class="font-semibold text-foreground tabular-nums">
        {{ formatRupiah(currentBalance) }}
      </span>
    </div>
    <ServiceUnavailable
      v-else-if="isError"
      data-testid="withdraw-balance-retry"
      subject="Saldo tabungan"
      message="Terjadi gangguan saat mengambil saldo, atau rekening tabungan ini belum aktif."
      :retry="() => emit('retry')"
    />
    <div
      v-else-if="isPending"
      class="flex items-center justify-between gap-2"
    >
      <span class="text-muted-foreground">Saldo tersedia</span>
      <span class="text-muted-foreground">Memuat saldo...</span>
    </div>
  </div>
</template>
