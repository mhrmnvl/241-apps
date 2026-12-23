<script setup lang="ts">
import {
  formatDate,
  formatRupiah,
} from '@mts241alikhlash/web-shared/utils/format'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import {
  PAYMENT_STATUS_LABELS,
  PAYMENT_STATUS_VARIANTS,
} from '../../shared/constants'
import type { PreviewableFile } from '../../shared/types'
import type { AdmissionPaymentDto } from '../types'

defineProps<{
  payment: AdmissionPaymentDto
  onPreview?: (file: PreviewableFile) => void
}>()
</script>

<template>
  <Card
    gap="none"
    class="overflow-hidden"
  >
    <CardHeader
      standard
      class="flex flex-row items-center justify-between gap-2"
    >
      <CardTitle size="md">Status Pembayaran</CardTitle>
      <Badge :variant="PAYMENT_STATUS_VARIANTS[payment.status]">
        {{ PAYMENT_STATUS_LABELS[payment.status] }}
      </Badge>
    </CardHeader>
    <CardContent
      variant="standard"
      class="space-y-2 text-control"
    >
      <p>Nominal: {{ formatRupiah(payment.amount) }}</p>
      <p v-if="payment.transferDate">
        Tanggal transfer: {{ formatDate(payment.transferDate, 'long') }}
      </p>
      <p
        v-if="payment.note"
        class="text-destructive"
      >
        Catatan: {{ payment.note }}
      </p>
      <Button
        v-if="payment.proofFile && onPreview"
        type="button"
        variant="outline"
        size="sm"
        @click="onPreview(payment.proofFile)"
      >
        Lihat Bukti Transfer
      </Button>
    </CardContent>
  </Card>
</template>
