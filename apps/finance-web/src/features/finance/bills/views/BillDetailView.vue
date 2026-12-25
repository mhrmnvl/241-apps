<script setup lang="ts">
import { CreditCard, SlidersHorizontal, XCircle } from '@lucide/vue'
import { PageCard, ServiceUnavailable } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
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
  <PageCard
    data-testid="bill-detail-view"
    :title="
      detail.bill.value
        ? `Detail Tagihan ${detail.bill.value.billNumber}`
        : 'Detail Tagihan'
    "
    back-label="Kembali ke tagihan"
    @back="goBack"
  >
    <template #actions>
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
    </template>

    <Alert
      v-if="!detail.canRead.value"
      variant="destructive"
      role="alert"
      class="shrink-0"
    >
      <AlertTitle>Akses detail tagihan ditolak</AlertTitle>
      <AlertDescription class="flex items-center justify-between gap-2">
        <span>
          Anda memerlukan izin finance-bills.read untuk melihat detail tagihan.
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

    <ServiceUnavailable
      v-else-if="detail.isError.value || !detail.bill.value"
      subject="Detail tagihan"
      message="Data tagihan tidak ditemukan atau gagal diambil."
      :retry="() => void detail.refetch()"
    />

    <BillDetailSections
      v-else
      :bill="detail.bill.value"
      :can-void="detail.canVoid.value"
      :item-columns="itemColumns"
      :adjustment-columns="adjustmentColumns"
    />

    <template
      v-if="
        detail.canRead.value &&
        !detail.isPending.value &&
        !detail.isError.value &&
        detail.bill.value
      "
      #dialogs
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
  </PageCard>
</template>
