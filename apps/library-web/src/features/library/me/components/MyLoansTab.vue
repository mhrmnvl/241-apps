<script setup lang="ts">
import { computed, ref } from 'vue'
import { Filter } from '@lucide/vue'
import { DataTable, DataTableEmpty } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import type { AcceptableValue } from '@mts241alikhlash/ui/select'
import LibraryFilterDialog from '@/shared/components/LibraryFilterDialog.vue'
import { LOAN_STATUS_LABELS } from '@/shared/labels'
import type { MyBookLoan, MyLoanStatus } from '../types'
import { createMyLoanColumns } from './myLoanColumns'

defineProps<{
  loans: MyBookLoan[]
  totalLoans: number
  page: number
  pageSize: number
  status: MyLoanStatus | 'ALL'
  isPending: boolean
  isError: boolean
}>()

const emit = defineEmits<{
  'update:page': [value: number]
  'update:pageSize': [value: number]
  'update:status': [value: MyLoanStatus | 'ALL']
  retry: []
}>()

const filterOpen = ref(false)
const columns = computed(() => createMyLoanColumns())
const statusOptions: readonly MyLoanStatus[] = ['ACTIVE', 'RETURNED', 'LOST']

function onStatusChange(val: AcceptableValue) {
  if (
    val === 'ALL' ||
    val === 'ACTIVE' ||
    val === 'RETURNED' ||
    val === 'LOST'
  ) {
    emit('update:status', val)
  }
}
</script>

<template>
  <Alert
    v-if="isError"
    variant="destructive"
    role="alert"
  >
    <AlertTitle>Gagal memuat pinjaman Anda</AlertTitle>
    <AlertDescription class="flex items-center justify-between gap-2">
      <span>Terjadi kesalahan saat mengambil riwayat peminjaman.</span>
      <Button
        type="button"
        variant="outline"
        @click="emit('retry')"
      >
        Muat Ulang
      </Button>
    </AlertDescription>
  </Alert>

  <DataTable
    v-else
    mobile="cards"
    :columns="columns"
    :data="loans"
    :total-items="totalLoans"
    :page="page"
    :page-size="pageSize"
    :is-loading="isPending"
    item-label="pinjaman"
    @update:page="emit('update:page', $event)"
    @update:page-size="emit('update:pageSize', $event)"
  >
    <template #filters>
      <Select
        :model-value="status"
        @update:model-value="onStatusChange"
      >
        <SelectTrigger
          aria-label="Filter status pinjaman saya"
          class="w-40"
        >
          <SelectValue />
        </SelectTrigger>
        <SelectContent>
          <SelectItem value="ALL">Semua status</SelectItem>
          <SelectItem
            v-for="opt in statusOptions"
            :key="opt"
            :value="opt"
          >
            {{ LOAN_STATUS_LABELS[opt] }}
          </SelectItem>
        </SelectContent>
      </Select>
    </template>
    <template #mobile-filter>
      <Button
        type="button"
        variant="outline"
        class="shrink-0"
        @click="filterOpen = true"
      >
        <Filter aria-hidden="true" />
        Filter
      </Button>
    </template>
    <template #empty>
      <DataTableEmpty message="Anda belum memiliki catatan peminjaman." />
    </template>
  </DataTable>

  <LibraryFilterDialog
    v-model:open="filterOpen"
    title="Filter Pinjaman Saya"
    description="Saring riwayat pinjaman menurut status."
    @reset="emit('update:status', 'ALL')"
  >
    <Select
      :model-value="status"
      @update:model-value="onStatusChange"
    >
      <SelectTrigger class="w-full"><SelectValue /></SelectTrigger>
      <SelectContent>
        <SelectItem value="ALL">Semua status</SelectItem>
        <SelectItem
          v-for="opt in statusOptions"
          :key="opt"
          :value="opt"
        >
          {{ LOAN_STATUS_LABELS[opt] }}
        </SelectItem>
      </SelectContent>
    </Select>
  </LibraryFilterDialog>
</template>
