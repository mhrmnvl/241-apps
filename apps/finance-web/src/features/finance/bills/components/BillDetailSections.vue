<script setup lang="ts">
import { DataTable, DataTableEmpty } from '@mts241alikhlash/ui'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import type {
  BillAdjustmentItem,
  BillLineItem,
  StudentBillItem,
  TableColumn,
} from '../../shared/types'
import BillSummaryCard from './BillSummaryCard.vue'

defineProps<{
  bill: StudentBillItem
  canVoid: boolean
  itemColumns: TableColumn<BillLineItem>[]
  adjustmentColumns: TableColumn<BillAdjustmentItem>[]
}>()
</script>

<template>
  <BillSummaryCard
    :bill="bill"
    :can-void="canVoid"
  />

  <Card
    gap="none"
    class="shrink-0"
    data-testid="bill-items-section"
  >
    <CardHeader standard>
      <CardTitle size="md">Rincian Komponen Tagihan</CardTitle>
    </CardHeader>
    <CardContent variant="standard">
      <DataTable
        mobile="cards"
        :columns="itemColumns"
        :data="bill.items"
        hide-pagination
        hide-per-page
        item-label="komponen tagihan"
      >
        <template #empty>
          <DataTableEmpty message="Tidak ada item pada tagihan ini." />
        </template>
      </DataTable>
    </CardContent>
  </Card>

  <Card
    gap="none"
    class="shrink-0"
    data-testid="bill-adjustments-section"
  >
    <CardHeader standard>
      <CardTitle size="md">Riwayat Potongan &amp; Hapus Buku</CardTitle>
    </CardHeader>
    <CardContent variant="standard">
      <DataTable
        mobile="cards"
        :columns="adjustmentColumns"
        :data="bill.adjustments"
        hide-pagination
        hide-per-page
        item-label="koreksi tagihan"
      >
        <template #empty>
          <DataTableEmpty
            message="Belum ada riwayat potongan atau hapus buku pada tagihan ini."
          />
        </template>
      </DataTable>
    </CardContent>
  </Card>
</template>
