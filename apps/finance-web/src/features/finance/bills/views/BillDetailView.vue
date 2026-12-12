<script setup lang="ts">
import { CreditCard, SlidersHorizontal, XCircle } from '@lucide/vue'
import { BackButton } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import VoidReasonDialog from '../../shared/components/VoidReasonDialog.vue'
import AdjustBillDialog from '../components/AdjustBillDialog.vue'
import BillDetailSections from '../components/BillDetailSections.vue'
import { useBillDetailPage } from '../composables/useBillDetailPage'

const {
  detail,
  adjustDialogOpen,
  adjustItemId,
  adjustError,
  voidDialogOpen,
  voidError,
  canPayBill,
  canShowAdjustAction,
  canVoidBill,
  itemColumns,
  adjustmentColumns,
  goBack,
  goPayBill,
  openAdjust,
  openVoid,
  handleAdjust,
  handleVoid,
} = useBillDetailPage()
</script>

<template>
  <div
    class="flex min-h-0 flex-1 flex-col"
    data-testid="bill-detail-view"
  >
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <div class="flex min-w-0 items-center gap-3">
          <BackButton
            label="Kembali ke tagihan"
            @click="goBack"
          />
          <CardTitle size="lg">
            Detail Tagihan{{
              detail.bill.value ? ` ${detail.bill.value.billNumber}` : ''
            }}
          </CardTitle>
        </div>

        <div
          v-if="detail.bill.value"
          class="flex shrink-0 flex-wrap items-center gap-2"
        >
          <Button
            v-if="canPayBill"
            type="button"
            data-testid="pay-bill-button"
            @click="goPayBill"
          >
            <CreditCard aria-hidden="true" />
            Bayar Tagihan
          </Button>
          <Button
            v-if="canShowAdjustAction"
            type="button"
            variant="outline"
            data-testid="open-adjust-bill-button"
            @click="openAdjust()"
          >
            <SlidersHorizontal aria-hidden="true" />
            Koreksi (Potongan / Hapus Buku)
          </Button>
          <Button
            v-if="detail.canVoid.value && detail.bill.value.status !== 'VOIDED'"
            type="button"
            variant="destructive"
            :disabled="!canVoidBill"
            data-testid="open-void-bill-button"
            @click="openVoid"
          >
            <XCircle aria-hidden="true" />
            Batalkan Tagihan
          </Button>
        </div>
      </CardHeader>

      <CardContent
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto px-4 pt-2 pb-4"
      >
        <Alert
          v-if="!detail.canRead.value"
          variant="destructive"
          role="alert"
          class="shrink-0"
        >
          <AlertTitle>Akses detail tagihan ditolak</AlertTitle>
          <AlertDescription class="flex items-center justify-between gap-2">
            <span>
              Anda memerlukan izin finance-bills.read untuk melihat detail
              tagihan.
            </span>
            <Button
              type="button"
              variant="outline"
              @click="goBack"
            >
              Kembali ke Tagihan
            </Button>
          </AlertDescription>
        </Alert>

        <div
          v-else-if="detail.isPending.value"
          class="shrink-0 space-y-3"
        >
          <Skeleton class="h-20 w-full" />
          <Skeleton class="h-48 w-full" />
        </div>

        <Alert
          v-else-if="detail.isError.value || !detail.bill.value"
          variant="destructive"
          role="alert"
          class="shrink-0"
        >
          <AlertTitle>Gagal memuat detail tagihan</AlertTitle>
          <AlertDescription
            class="flex flex-wrap items-center justify-between gap-2"
          >
            <span>Data tagihan tidak ditemukan atau gagal diambil.</span>
            <div class="flex gap-2">
              <Button
                type="button"
                variant="outline"
                @click="goBack"
              >
                Kembali ke Tagihan
              </Button>
              <Button
                type="button"
                variant="outline"
                @click="() => void detail.refetch()"
              >
                Muat Ulang
              </Button>
            </div>
          </AlertDescription>
        </Alert>

        <BillDetailSections
          v-else
          :bill="detail.bill.value"
          :can-void="detail.canVoid.value"
          :item-columns="itemColumns"
          :adjustment-columns="adjustmentColumns"
        />
      </CardContent>
      <CardFooter plain />
    </Card>

    <template
      v-if="
        detail.canRead.value &&
        !detail.isPending.value &&
        !detail.isError.value &&
        detail.bill.value
      "
    >
      <AdjustBillDialog
        v-model:open="adjustDialogOpen"
        :items="detail.bill.value.items"
        :initial-item-id="adjustItemId"
        :submitting="detail.adjustMutation.isPending.value"
        :error-message="adjustError"
        @submit="handleAdjust"
      />

      <VoidReasonDialog
        v-model:open="voidDialogOpen"
        title="Batalkan Tagihan"
        confirm-label="Batalkan Tagihan"
        :document-number="detail.bill.value.billNumber"
        :submitting="detail.voidMutation.isPending.value"
        :error-message="voidError"
        @submit="handleVoid"
      />
    </template>
  </div>
</template>
