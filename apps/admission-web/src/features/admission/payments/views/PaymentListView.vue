<script setup lang="ts">
import { Plus } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { DataTable, SearchInput } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import {
  queryEnum,
  queryInt,
  queryString,
  useQueryState,
} from '@mts241alikhlash/web-shared/composables/useQueryState'
import { useQuery } from '@tanstack/vue-query'
import { computed, ref, useId, watch } from 'vue'
import { RouterLink } from 'vue-router'
import { extractAdmissionError } from '@/shared/error'
import FilePreviewDialog from '../../shared/components/FilePreviewDialog.vue'
import { useFilePreview } from '../../shared/composables/useFilePreview'
import { admissionKeys } from '../../shared/queryKeys'
import { listWaves } from '../../waves/api/waveApi'
import { buildPaymentColumns } from '../components/PaymentColumns'
import PaymentReasonDialog from '../components/PaymentReasonDialog.vue'
import PaymentTabsBar from '../components/PaymentTabsBar.vue'
import { usePaymentQueue } from '../composables/usePaymentQueue'
import type { PaymentQueueRowDto, PaymentQueueStatus } from '../types'

const { can } = useRoleGuard()
const preview = useFilePreview()
const canVerify = computed(() => can('admission-payments.verify'))
const canCreate = computed(() => can('admission-payments.create'))

const status = useQueryState<PaymentQueueStatus>(
  'status',
  queryEnum(['PENDING', 'VERIFIED', 'REJECTED'] as const, 'PENDING'),
)
const search = useQueryState('search', queryString(''))
const waveFilter = useQueryState('waveId', queryString('ALL'))
const page = useQueryState('page', queryInt(1, 1))
const limit = useQueryState('limit', queryInt(10, 1))
const waveId = useId()

watch([status, search, waveFilter], () => {
  page.value = 1
})

const queryParams = computed(() => ({
  status: status.value,
  search: search.value.trim() || undefined,
  waveId: waveFilter.value === 'ALL' ? undefined : waveFilter.value,
  page: page.value,
  limit: limit.value,
}))

const { queueQuery, acting, verifyPayment, cancelPayment } =
  usePaymentQueue(queryParams)

const wavesQuery = useQuery({
  queryKey: admissionKeys.waves.list({ limit: 100 }),
  queryFn: () => listWaves({ limit: 100 }),
  staleTime: 60_000,
})

const counts = computed(
  () =>
    queueQuery.data.value?.meta.counts ?? {
      pending: 0,
      verified: 0,
      rejected: 0,
    },
)

const reasonKind = ref<'reject' | 'cancel' | null>(null)
const reasonRow = ref<PaymentQueueRowDto | null>(null)

const columns = computed(() =>
  buildPaymentColumns({
    canVerify: canVerify.value,
    acting: acting.value,
    onPreview: preview.show,
    onVerify: (row) => void verifyPayment(row.applicationId, 'VERIFIED'),
    onReject: (row) => {
      reasonRow.value = row
      reasonKind.value = 'reject'
    },
    onCancel: (row) => {
      reasonRow.value = row
      reasonKind.value = 'cancel'
    },
  }),
)

const loadError = computed(() =>
  queueQuery.isError.value
    ? extractAdmissionError(
        queueQuery.error.value,
        'Gagal memuat antrean pembayaran.',
      )
    : null,
)

async function handleReasonConfirm(note: string): Promise<void> {
  if (!reasonRow.value || !reasonKind.value) return
  if (reasonKind.value === 'reject') {
    await verifyPayment(reasonRow.value.applicationId, 'REJECTED', note)
  } else {
    await cancelPayment(reasonRow.value.applicationId, note)
  }
  reasonKind.value = null
  reasonRow.value = null
}
</script>

<template>
  <div class="space-y-4 p-4 sm:p-6">
    <div class="flex flex-wrap items-center justify-between gap-3">
      <div>
        <h1 class="text-xl font-semibold">Antrean Pembayaran</h1>
        <p class="text-sm text-muted-foreground">
          Verifikasi bukti transfer biaya pendaftaran calon santri.
        </p>
      </div>
      <Button
        v-if="canCreate"
        as-child
      >
        <RouterLink to="/admin/payments/new">
          <Plus class="size-4" />
          Catat Pembayaran
        </RouterLink>
      </Button>
    </div>

    <PaymentTabsBar
      v-model="status"
      :counts="counts"
    />

    <div
      v-if="loadError"
      role="alert"
      class="space-y-3 rounded-md border border-destructive/30 bg-destructive/5 p-4"
    >
      <p class="text-control text-destructive">{{ loadError }}</p>
      <Button
        variant="outline"
        size="sm"
        @click="queueQuery.refetch()"
      >
        Coba lagi
      </Button>
    </div>

    <DataTable
      v-else
      :columns="columns"
      :data="queueQuery.data.value?.data ?? []"
      :total-items="queueQuery.data.value?.meta.total ?? 0"
      :page="page"
      :page-size="limit"
      :is-loading="queueQuery.isLoading.value"
      mobile="cards"
      item-label="pembayaran"
      @update:page="page = $event"
      @update:page-size="
        (size) => {
          limit = size
          page = 1
        }
      "
    >
      <template #filters>
        <FloatingLabelField
          label="Gelombang"
          :for="waveId"
          class="w-44"
          floating
        >
          <Select v-model="waveFilter">
            <SelectTrigger
              :id="waveId"
              class="w-full"
            >
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              <SelectItem value="ALL">Semua</SelectItem>
              <SelectItem
                v-for="wave in wavesQuery.data.value?.data ?? []"
                :key="wave.id"
                :value="wave.id"
              >
                {{ wave.name }}
              </SelectItem>
            </SelectContent>
          </Select>
        </FloatingLabelField>
      </template>

      <template #header-right>
        <SearchInput
          :model-value="search"
          class="sm:w-48"
          label="Cari pendaftar"
          @update:model-value="search = $event ?? ''"
        />
      </template>
    </DataTable>

    <PaymentReasonDialog
      :kind="reasonKind"
      :row="reasonRow"
      :acting="acting"
      @close="
        () => {
          reasonKind = null
          reasonRow = null
        }
      "
      @confirm="handleReasonConfirm"
    />

    <FilePreviewDialog
      v-model:open="preview.open.value"
      :file="preview.file.value"
    />
  </div>
</template>
