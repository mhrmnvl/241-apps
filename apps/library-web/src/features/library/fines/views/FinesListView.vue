<script setup lang="ts">
import { computed, ref } from 'vue'
import { Filter } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { DataTable, DataTableEmpty } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import type { AcceptableValue } from '@mts241alikhlash/ui/select'
import LibraryFilterDialog from '@/shared/components/LibraryFilterDialog.vue'
import { extractLibraryError } from '@/shared/format'
import { FINE_STATUS_LABELS } from '@/shared/labels'
import { createFineColumns } from '../components/fineColumns'
import WaiveFineDialog from '../components/WaiveFineDialog.vue'
import { useFines } from '../composables/useFines'
import type { FineStatus, LoanFine, WaiveFineInput } from '../types'

const { can } = useRoleGuard()
const canManage = computed(() => can('library-fines.manage'))
const {
  page,
  pageSize,
  status,
  fines,
  totalItems,
  isPending,
  isError,
  refetch,
  payMutation,
  waiveMutation,
} = useFines()

const filterOpen = ref(false)
const waiveDialogOpen = ref(false)
const activeFine = ref<LoanFine | null>(null)
const waiveError = ref<string | null>(null)
const statusOptions: readonly FineStatus[] = ['UNPAID', 'PAID', 'WAIVED']

function onStatusChange(val: AcceptableValue) {
  if (val === 'ALL' || val === 'UNPAID' || val === 'PAID' || val === 'WAIVED') {
    status.value = val
  }
}

function openWaive(fine: LoanFine) {
  activeFine.value = fine
  waiveError.value = null
  waiveDialogOpen.value = true
}

async function handleWaive(payload: { id: string; data: WaiveFineInput }) {
  waiveError.value = null
  try {
    await waiveMutation.mutateAsync(payload)
    waiveDialogOpen.value = false
  } catch (error: unknown) {
    waiveError.value = extractLibraryError(error, 'Gagal membebaskan denda.')
  }
}

const columns = computed(() =>
  createFineColumns({
    canManage: canManage.value,
    onPay: (fine) => payMutation.mutate(fine.id),
    onWaive: openWaive,
  }),
)
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Denda</CardTitle>
      </CardHeader>

      <CardContent
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto px-4 pt-2 pb-4"
      >
        <Alert
          v-if="isError"
          variant="destructive"
          role="alert"
        >
          <AlertTitle>Gagal memuat daftar denda</AlertTitle>
          <AlertDescription class="flex items-center justify-between gap-2">
            <span>Terjadi kesalahan saat mengambil data denda.</span>
            <Button
              type="button"
              variant="outline"
              @click="() => void refetch()"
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
          :total-items="totalItems"
          :page="page"
          :page-size="pageSize"
          :is-loading="isPending"
          item-label="denda"
          @update:page="page = $event"
          @update:page-size="pageSize = $event"
        >
          <template #filters>
            <Select
              :model-value="status"
              @update:model-value="onStatusChange"
            >
              <SelectTrigger
                aria-label="Filter status denda"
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
            <DataTableEmpty message="Tidak ada data denda pada filter ini." />
          </template>
        </DataTable>
      </CardContent>
      <CardFooter plain />
    </Card>

    <LibraryFilterDialog
      v-model:open="filterOpen"
      title="Filter Denda"
      description="Saring denda menurut status pembayaran."
      @reset="status = 'UNPAID'"
    >
      <Select
        :model-value="status"
        @update:model-value="onStatusChange"
      >
        <SelectTrigger class="w-full">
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
    </LibraryFilterDialog>

    <WaiveFineDialog
      v-if="canManage"
      v-model:open="waiveDialogOpen"
      :fine="activeFine"
      :submitting="waiveMutation.isPending.value"
      :error-message="waiveError"
      @submit="handleWaive"
    />
  </div>
</template>
