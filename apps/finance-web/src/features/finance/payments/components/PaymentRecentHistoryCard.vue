<script setup lang="ts">
import {
  formatDate,
  formatRupiah,
} from '@mts241alikhlash/web-shared/utils/format'
import { Printer } from '@lucide/vue'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import {
  PAYMENT_METHOD_LABELS,
  PAYMENT_STATUS_LABELS,
} from '../../shared/config'
import type { StudentPaymentItem } from '../../shared/types'

defineProps<{
  isLoading: boolean
  payments: readonly StudentPaymentItem[]
}>()

const emit = defineEmits<{
  openReceipt: [paymentId: string]
}>()
</script>

<template>
  <Card gap="none">
    <CardHeader standard>
      <CardTitle size="md">Riwayat Pembayaran Terakhir</CardTitle>
    </CardHeader>

    <CardContent
      variant="standard"
      class="space-y-2"
    >
      <div
        v-if="isLoading"
        class="space-y-2"
      >
        <Skeleton class="h-10 w-full" />
      </div>

      <p
        v-else-if="payments.length === 0"
        class="text-control text-muted-foreground"
      >
        Belum ada riwayat pembayaran untuk pembayar ini.
      </p>

      <div
        v-else
        class="divide-y divide-border rounded-md border"
      >
        <div
          v-for="payment in payments"
          :key="payment.id"
          class="flex flex-wrap items-center justify-between gap-2 px-3 py-2"
        >
          <div class="min-w-0">
            <div class="flex items-center gap-2">
              <span class="font-medium text-foreground tabular-nums">
                {{ payment.receiptNumber }}
              </span>
              <Badge
                :variant="
                  payment.status === 'POSTED' ? 'success' : 'destructive'
                "
              >
                {{ PAYMENT_STATUS_LABELS[payment.status] }}
              </Badge>
            </div>
            <p class="text-control text-muted-foreground tabular-nums">
              {{ formatDate(payment.paymentDate) }} ·
              {{ PAYMENT_METHOD_LABELS[payment.paymentMethod] }}
            </p>
          </div>
          <div class="flex items-center gap-2">
            <span class="font-semibold text-foreground tabular-nums">
              {{ formatRupiah(payment.totalAmount) }}
            </span>
            <Button
              type="button"
              variant="outline"
              size="xs"
              @click="emit('openReceipt', payment.id)"
            >
              <Printer aria-hidden="true" />
              Kuitansi
            </Button>
          </div>
        </div>
      </div>
    </CardContent>
  </Card>
</template>
