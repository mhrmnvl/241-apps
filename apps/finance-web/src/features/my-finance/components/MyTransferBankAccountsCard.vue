<script setup lang="ts">
import { Copy, Send } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import type { MeBankAccountItem } from '@/features/finance/shared/types'

defineProps<{
  bankAccounts: readonly MeBankAccountItem[]
}>()

const emit = defineEmits<{
  openDialog: []
  copyAccountNumber: [accountNumber: string]
}>()
</script>

<template>
  <div class="space-y-3 rounded-md border bg-muted/20 p-4">
    <div class="flex flex-wrap items-center justify-between gap-2">
      <div>
        <h3 class="text-control font-semibold text-foreground">
          Rekening Bank Resmi Madrasah
        </h3>
        <p class="text-xs text-muted-foreground">
          Lakukan transfer ke salah satu rekening di bawah, lalu kirim bukti
          transfer agar segera diverifikasi bendahara.
        </p>
      </div>
      <Button
        type="button"
        :disabled="bankAccounts.length === 0"
        data-testid="open-transfer-confirmation-button"
        @click="emit('openDialog')"
      >
        <Send aria-hidden="true" />
        Kirim Konfirmasi
      </Button>
    </div>

    <div
      v-if="bankAccounts.length === 0"
      class="text-control text-muted-foreground"
    >
      Belum ada rekening bank aktif yang tersedia untuk transfer.
    </div>

    <div
      v-else
      class="grid gap-3 sm:grid-cols-2 lg:grid-cols-3"
    >
      <div
        v-for="account in bankAccounts"
        :key="account.id"
        class="flex items-start justify-between gap-2 rounded-md border bg-card p-3"
      >
        <div class="min-w-0 space-y-0.5">
          <p class="text-control font-semibold text-foreground">
            {{ account.bankName || account.name }}
          </p>
          <p class="text-sm font-semibold text-primary tabular-nums">
            {{ account.accountNumber || '-' }}
          </p>
          <p
            v-if="account.accountHolder"
            class="text-xs text-muted-foreground"
          >
            a.n. {{ account.accountHolder }}
          </p>
        </div>
        <Button
          v-if="account.accountNumber"
          type="button"
          variant="outline"
          size="icon-sm"
          aria-label="Salin nomor rekening"
          @click="emit('copyAccountNumber', account.accountNumber)"
        >
          <Copy aria-hidden="true" />
        </Button>
      </div>
    </div>
  </div>
</template>
