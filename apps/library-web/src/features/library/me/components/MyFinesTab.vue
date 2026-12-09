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
import { FINE_STATUS_LABELS } from '@/shared/labels'
import type { MyFineStatus, MyLoanFine } from '../types'
import { createMyFineColumns } from './myFineColumns'

defineProps<{
  fines: MyLoanFine[]
  totalFines: number
  page: number
  pageSize: number
  status: MyFineStatus | 'ALL'
  isPending: boolean
  isError: boolean
}>()

const emit = defineEmits<{
  'update:page': [value: number]
  'update:pageSize': [value: number]
  'update:status': [value: MyFineStatus | 'ALL']
  retry: []
}>()

const filterOpen = ref(false)
const columns = computed(() => createMyFineColumns())
const statusOptions: readonly MyFineStatus[] = ['UNPAID', 'PAID', 'WAIVED']

function onStatusChange(val: AcceptableValue) {
  if (val === 'ALL' || val === 'UNPAID' || val === 'PAID' || val === 'WAIVED') {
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
    <AlertTitle>Gagal memuat denda Anda</AlertTitle>
    <AlertDescription class="flex items-center justify-between gap-2">
      <span>Terjadi kesalahan saat mengambil catatan denda.</span>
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
    :data="fines"
    :total-items="totalFines"
    :page="page"
    :page-size="pageSize"
    :is-loading="isPending"
    item-label="denda"
    @update:page="emit('update:page', $event)"
    @update:page-size="emit('update:pageSize', $event)"
  >
    <template #filters>
      <Select
        :model-value="status"
        @update:model-value="onStatusChange"
      >
        <SelectTrigger
          aria-label="Filter status denda saya"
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
            {{ FINE_STATUS_LABELS[opt] }}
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
      <DataTableEmpty message="Anda tidak memiliki catatan denda." />
    </template>
  </DataTable>

  <LibraryFilterDialog
    v-model:open="filterOpen"
    title="Filter Denda Saya"
    description="Saring catatan denda menurut status."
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
          {{ FINE_STATUS_LABELS[opt] }}
        </SelectItem>
      </SelectContent>
    </Select>
  </LibraryFilterDialog>
</template>
