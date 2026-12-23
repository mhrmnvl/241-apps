<script setup lang="ts">
import { formatRupiah } from '@mts241alikhlash/web-shared/utils/format'
import { Button } from '@mts241alikhlash/ui/button'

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
    <div
      v-else-if="isError"
      class="flex items-center justify-between gap-2 text-destructive"
      role="alert"
    >
      <span>Gagal memuat saldo tabungan atau rekening belum aktif.</span>
      <Button
        type="button"
        variant="outline"
        size="xs"
        data-testid="withdraw-balance-retry"
        @click="emit('retry')"
      >
        Muat Ulang
      </Button>
    </div>
    <div
      v-else-if="isPending"
      class="flex items-center justify-between gap-2"
    >
      <span class="text-muted-foreground">Saldo tersedia</span>
      <span class="text-muted-foreground">Memuat saldo...</span>
    </div>
  </div>
</template>
