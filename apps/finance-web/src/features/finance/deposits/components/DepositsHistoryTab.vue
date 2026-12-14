<script setup lang="ts">
import { computed } from 'vue'
import { RefreshCw } from '@lucide/vue'
import { SearchInput } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import type { PaginationMeta } from '@mts241alikhlash/web-shared/types/api'
import { computeTotalPages } from '../../shared/pagination'
import type {
  CashierDepositItem,
  CashierDepositStatus,
} from '../../shared/types'
import DepositsHistoryTable from './DepositsHistoryTable.vue'

const props = defineProps<{
  deposits: CashierDepositItem[]
  depositsMeta: PaginationMeta | null
  loading: boolean
  error: boolean
  actionError: string | null
  canCreate: boolean
  canApprove: boolean
  submitPending: boolean
  receivePending: boolean
}>()

const emit = defineEmits<{
  refetch: []
  print: [deposit: CashierDepositItem]
  edit: [deposit: CashierDepositItem]
  submit: [deposit: CashierDepositItem]
  receive: [deposit: CashierDepositItem]
  reject: [deposit: CashierDepositItem]
}>()

const page = defineModel<number>('page', { required: true })
const statusFilter = defineModel<'ALL' | CashierDepositStatus>('statusFilter', {
  required: true,
})
const search = defineModel<string>('search', { required: true })

const totalPages = computed(() =>
  props.depositsMeta
    ? computeTotalPages(props.depositsMeta.total, props.depositsMeta.limit)
    : 1,
)
</script>

<template>
  <div class="space-y-4">
    <div class="flex flex-wrap items-center justify-between gap-3">
      <div class="w-44">
        <Select v-model="statusFilter">
          <SelectTrigger>
            <SelectValue placeholder="Semua Status" />
          </SelectTrigger>
          <SelectContent>
            <SelectItem value="ALL">Semua Status</SelectItem>
            <SelectItem value="DRAFT">Draf</SelectItem>
            <SelectItem value="SUBMITTED">Diajukan</SelectItem>
            <SelectItem value="RECEIVED">Diterima</SelectItem>
            <SelectItem value="REJECTED">Ditolak</SelectItem>
          </SelectContent>
        </Select>
      </div>

      <SearchInput
        v-model="search"
        class="w-full sm:w-64"
        label="Cari no. setoran atau catatan"
      />
    </div>

    <Alert
      v-if="actionError"
      variant="destructive"
      role="alert"
    >
      <AlertDescription>{{ actionError }}</AlertDescription>
    </Alert>

    <Alert
      v-if="error"
      variant="destructive"
      role="alert"
    >
      <AlertTitle>Gagal memuat daftar setoran</AlertTitle>
      <AlertDescription class="flex items-center justify-between gap-2">
        <span>Terjadi gangguan saat mengambil daftar setoran.</span>
        <Button
          type="button"
          variant="outline"
          @click="emit('refetch')"
        >
          <RefreshCw aria-hidden="true" />
          Muat Ulang
        </Button>
      </AlertDescription>
    </Alert>

    <div
      v-else-if="loading && deposits.length === 0"
      class="space-y-2"
    >
      <Skeleton class="h-12 w-full" />
      <Skeleton class="h-12 w-full" />
    </div>

    <div
      v-else-if="deposits.length === 0"
      class="rounded-md border p-8 text-center text-control text-muted-foreground"
    >
      Belum ada setoran kasir yang tercatat.
    </div>

    <DepositsHistoryTable
      v-else
      :deposits="deposits"
      :can-create="canCreate"
      :can-approve="canApprove"
      :submit-pending="submitPending"
      :receive-pending="receivePending"
      @print="emit('print', $event)"
      @edit="emit('edit', $event)"
      @submit="emit('submit', $event)"
      @receive="emit('receive', $event)"
      @reject="emit('reject', $event)"
    />

    <div
      v-if="depositsMeta && totalPages > 1"
      class="flex items-center justify-between gap-2 text-control text-muted-foreground"
    >
      <span> Halaman {{ depositsMeta.page }} dari {{ totalPages }} </span>
      <div class="flex items-center gap-2">
        <Button
          type="button"
          variant="outline"
          size="sm"
          :disabled="page <= 1"
          @click="page -= 1"
        >
          Sebelumnya
        </Button>
        <Button
          type="button"
          variant="outline"
          size="sm"
          :disabled="page >= totalPages"
          @click="page += 1"
        >
          Berikutnya
        </Button>
      </div>
    </div>
  </div>
</template>
