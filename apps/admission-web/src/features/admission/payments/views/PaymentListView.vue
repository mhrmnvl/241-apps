<script setup lang="ts">
import { Plus } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { DataTable, SearchInput } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import {
  queryEnum,
  queryInt,
  queryString,
  useQueryState,
} from '@mts241alikhlash/web-shared/composables/useQueryState'
import { useQuery } from '@tanstack/vue-query'
import { computed, ref, watch } from 'vue'
import { RouterLink } from 'vue-router'
import { extractAdmissionError } from '@/shared/error'
import AdmissionFilterDialog from '../../shared/components/AdmissionFilterDialog.vue'
import AdmissionLoadError from '../../shared/components/AdmissionLoadError.vue'
import AdmissionMobileFilterButton from '../../shared/components/AdmissionMobileFilterButton.vue'
import FilePreviewDialog from '../../shared/components/FilePreviewDialog.vue'
import WaveFilterSelect from '../../shared/components/WaveFilterSelect.vue'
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
const limit = useQueryState('limit', queryInt(50, 1))
const filterOpen = ref(false)
const activeFilterCount = computed(() => (waveFilter.value !== 'ALL' ? 1 : 0))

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
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Antrean Pembayaran</CardTitle>
        <Button
          v-if="canCreate"
          class="shrink-0"
          as-child
        >
          <RouterLink to="/admin/payments/new">
            <Plus class="size-4" />
            Catat Pembayaran
          </RouterLink>
        </Button>
      </CardHeader>
      <CardContent
        variant="standard"
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto"
      >
        <PaymentTabsBar
          v-model="status"
          :counts="counts"
        />
        <AdmissionLoadError
          v-if="loadError"
          :message="loadError"
          @retry="queueQuery.refetch()"
        />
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
          @update:page-size="(size) => ((limit = size), (page = 1))"
        >
          <template #filters>
            <WaveFilterSelect
              v-model="waveFilter"
              :waves="wavesQuery.data.value?.data ?? []"
            />
          </template>
          <template #header-right>
            <SearchInput
              :model-value="search"
              class="sm:w-48"
              label="Cari pendaftar"
              @update:model-value="search = $event ?? ''"
            />
          </template>
          <template #mobile-toolbar>
            <SearchInput
              :model-value="search"
              class="w-full"
              label="Cari pendaftar"
              @update:model-value="search = $event ?? ''"
            />
          </template>
          <template #mobile-filter>
            <AdmissionMobileFilterButton
              :active-count="activeFilterCount"
              @click="filterOpen = true"
            />
          </template>
        </DataTable>
      </CardContent>
      <CardFooter plain />
    </Card>

    <AdmissionFilterDialog
      v-model:open="filterOpen"
      title="Filter Pembayaran"
      description="Saring antrean pembayaran berdasarkan gelombang."
      :active-count="activeFilterCount"
      @reset="waveFilter = 'ALL'"
    >
      <WaveFilterSelect
        v-model="waveFilter"
        :waves="wavesQuery.data.value?.data ?? []"
        full-width
      />
    </AdmissionFilterDialog>

    <PaymentReasonDialog
      :kind="reasonKind"
      :row="reasonRow"
      :acting="acting"
      @close="((reasonKind = null), (reasonRow = null))"
      @confirm="handleReasonConfirm"
    />

    <FilePreviewDialog
      v-model:open="preview.open.value"
      :file="preview.file.value"
    />
  </div>
</template>
