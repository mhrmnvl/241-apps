<script setup lang="ts">
import { formatRupiah } from '@mts241alikhlash/web-shared/utils/format'
import { Plus } from '@lucide/vue'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import {
  Empty,
  EmptyDescription,
  EmptyHeader,
  EmptyTitle,
} from '@mts241alikhlash/ui/empty'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import type { AllocationValidationResult } from '../schemas/paymentSchema'
import type {
  ActivityGroupKey,
  PayableActivityGroup,
} from '../utils/activityGroup'
import PaymentActivityGroupCard from './PaymentActivityGroupCard.vue'

defineProps<{
  canReadBills: boolean
  canQuickIssueBill: boolean
  selectedPayerUserId: string
  isLoading: boolean
  isError: boolean
  payableBillsCount: number
  payableItemsCount: number
  payableActivityGroups: readonly PayableActivityGroup[]
  visibleActivityGroups: readonly PayableActivityGroup[]
  allocations: Readonly<Record<string, number>>
  allocationValidation: AllocationValidationResult
  allocationSubmitted: boolean
  disabled?: boolean
}>()

const emit = defineEmits<{
  openQuickIssue: []
  fillAll: []
  refetchBills: []
  fillGroup: [group: PayableActivityGroup]
  setAllocation: [
    payload: { itemId: string; value: string | number | null | undefined },
  ]
}>()

const selectedActivityGroup = defineModel<'ALL' | ActivityGroupKey>(
  'selectedActivityGroup',
  { required: true },
)
</script>

<template>
  <Card gap="none">
    <CardHeader standard>
      <CardTitle size="md">Tagihan Belum Lunas</CardTitle>
      <div class="flex flex-wrap items-center gap-2">
        <span
          class="text-control font-semibold text-foreground tabular-nums"
          data-testid="payment-total-allocated"
        >
          Total: {{ formatRupiah(allocationValidation.totalAllocated) }}
        </span>
        <Button
          v-if="selectedPayerUserId && canQuickIssueBill"
          type="button"
          variant="outline"
          size="sm"
          :disabled="disabled"
          data-testid="quick-issue-bill-button"
          @click="emit('openQuickIssue')"
        >
          <Plus aria-hidden="true" />
          Tagihan Cepat
        </Button>
        <Button
          v-if="payableBillsCount > 0"
          type="button"
          variant="outline"
          size="sm"
          :disabled="disabled"
          @click="emit('fillAll')"
        >
          Bayar Semua
        </Button>
      </div>
    </CardHeader>

    <CardContent
      variant="standard"
      class="space-y-3"
    >
      <Alert
        v-if="!canReadBills"
        variant="destructive"
        role="alert"
      >
        <AlertDescription>
          Izin finance-bills.read diperlukan untuk memuat tagihan pembayar.
        </AlertDescription>
      </Alert>

      <p
        v-else-if="!selectedPayerUserId"
        class="rounded-md border border-dashed px-3 py-6 text-center text-control text-muted-foreground"
      >
        Pilih santri atau pendaftar terlebih dahulu untuk menampilkan daftar
        tagihan.
      </p>

      <div
        v-else-if="isLoading"
        class="space-y-2"
      >
        <Skeleton class="h-16 w-full" />
        <Skeleton class="h-16 w-full" />
      </div>

      <Alert
        v-else-if="isError"
        variant="destructive"
        role="alert"
      >
        <AlertDescription class="flex items-center justify-between gap-2">
          <span>Gagal memuat daftar tagihan pembayar.</span>
          <Button
            type="button"
            variant="outline"
            size="xs"
            @click="emit('refetchBills')"
          >
            Muat Ulang
          </Button>
        </AlertDescription>
      </Alert>

      <Empty
        v-else-if="payableBillsCount === 0"
        class="border"
      >
        <EmptyHeader>
          <EmptyTitle>Tidak ada tagihan belum lunas</EmptyTitle>
          <EmptyDescription>
            Seluruh tagihan pembayar ini sudah lunas atau belum diterbitkan.
          </EmptyDescription>
        </EmptyHeader>
      </Empty>

      <div
        v-else
        class="space-y-3"
      >
        <div
          class="flex flex-wrap items-center gap-2"
          role="group"
          aria-label="Filter kelompok kegiatan"
        >
          <Button
            type="button"
            size="xs"
            :variant="selectedActivityGroup === 'ALL' ? 'default' : 'outline'"
            data-testid="activity-chip-ALL"
            @click="selectedActivityGroup = 'ALL'"
          >
            Semua ({{ payableItemsCount }})
          </Button>
          <Button
            v-for="group in payableActivityGroups"
            :key="group.key"
            type="button"
            size="xs"
            :variant="
              selectedActivityGroup === group.key ? 'default' : 'outline'
            "
            :data-testid="`activity-chip-${group.key}`"
            @click="selectedActivityGroup = group.key"
          >
            {{ group.label }} ({{ group.entries.length }})
          </Button>
        </div>

        <PaymentActivityGroupCard
          v-for="group in visibleActivityGroups"
          :key="group.key"
          :group="group"
          :allocations="allocations"
          :item-errors="allocationValidation.itemErrors"
          :disabled="disabled"
          @fill-group="emit('fillGroup', $event)"
          @set-allocation="emit('setAllocation', $event)"
        />
      </div>

      <Alert
        v-if="allocationSubmitted && allocationValidation.summaryError"
        variant="destructive"
        role="alert"
        data-testid="payment-allocation-summary-error"
      >
        <AlertDescription>
          {{ allocationValidation.summaryError }}
        </AlertDescription>
      </Alert>
    </CardContent>
  </Card>
</template>
