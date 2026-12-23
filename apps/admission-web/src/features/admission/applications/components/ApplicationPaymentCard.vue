<script setup lang="ts">
import {
  formatDate,
  formatRupiah,
} from '@mts241alikhlash/web-shared/utils/format'
import { Check, Eye, X } from '@lucide/vue'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import DetailItem from '../../shared/components/DetailItem.vue'
import {
  PAYMENT_STATUS_LABELS,
  PAYMENT_STATUS_VARIANTS,
} from '../../shared/constants'
import type { PreviewableFile } from '../../shared/types'
import type { ApplicationReviewDto } from '../types'

defineProps<{
  payment: ApplicationReviewDto['payment']
  canVerifyPayment: boolean
  acting: boolean
}>()

const emit = defineEmits<{
  preview: [file: PreviewableFile]
  approve: []
  reject: []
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
      <CardTitle size="md">Pembayaran</CardTitle>
      <Badge
        v-if="payment"
        :variant="PAYMENT_STATUS_VARIANTS[payment.status]"
      >
        {{ PAYMENT_STATUS_LABELS[payment.status] }}
      </Badge>
    </CardHeader>
    <CardContent
      variant="standard"
      class="space-y-4"
    >
      <p
        v-if="!payment"
        class="text-control text-muted-foreground"
      >
        Belum ada bukti pembayaran yang diunggah.
      </p>
      <template v-else>
        <div class="grid gap-3 sm:grid-cols-2">
          <DetailItem
            label="Nominal"
            :value="formatRupiah(payment.amount)"
          />
          <DetailItem
            label="Tanggal Transfer"
            :value="formatDate(payment.transferDate, 'long')"
          />
          <DetailItem
            label="Bank Pengirim"
            :value="payment.bankName ?? '-'"
          />
          <DetailItem
            label="Pemilik Rekening"
            :value="payment.senderAccountName ?? '-'"
          />
        </div>
        <p
          v-if="payment.note"
          class="text-control text-destructive"
        >
          Catatan: {{ payment.note }}
        </p>
        <div class="flex flex-wrap gap-2">
          <Button
            v-if="payment.proofFile"
            variant="outline"
            size="sm"
            @click="emit('preview', payment.proofFile)"
          >
            <Eye class="size-3.5" />
            Lihat Bukti Transfer
          </Button>
          <Button
            v-if="canVerifyPayment && payment.status === 'PENDING'"
            size="sm"
            :disabled="acting"
            @click="emit('approve')"
          >
            <Check class="size-3.5" />
            Verifikasi Pembayaran
          </Button>
          <Button
            v-if="canVerifyPayment && payment.status === 'PENDING'"
            variant="destructive"
            size="sm"
            :disabled="acting"
            @click="emit('reject')"
          >
            <X class="size-3.5" />
            Tolak Pembayaran
          </Button>
        </div>
      </template>
    </CardContent>
  </Card>
</template>
