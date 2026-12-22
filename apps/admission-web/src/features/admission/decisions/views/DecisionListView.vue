<script setup lang="ts">
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { DataTable, SearchInput } from '@mts241alikhlash/ui'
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
  queryPageSize,
  queryString,
  useQueryState,
} from '@mts241alikhlash/web-shared/composables/useQueryState'
import { computed, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import { extractAdmissionError } from '@/shared/error'
import AdmissionFilterDialog from '../../shared/components/AdmissionFilterDialog.vue'
import AdmissionLoadError from '../../shared/components/AdmissionLoadError.vue'
import AdmissionMobileFilterButton from '../../shared/components/AdmissionMobileFilterButton.vue'
import WaveFilterSelect from '../../shared/components/WaveFilterSelect.vue'
import DecisionActionDialog from '../components/DecisionActionDialog.vue'
import { buildDecisionColumns } from '../components/DecisionColumns'
import DecisionResultBanner from '../components/DecisionResultBanner.vue'
import DecisionTabsBar from '../components/DecisionTabsBar.vue'
import { useDecisionController } from '../composables/useDecisionController'
import { useDecisionList } from '../composables/useDecisionList'
import type { DecisionTab } from '../types'

const router = useRouter()
const { can } = useRoleGuard()
const canDecide = computed(() => can('admission-decisions.decide'))

const tab = useQueryState<DecisionTab>(
  'tab',
  queryEnum(['waiting', 'accepted', 'rejected'] as const, 'waiting'),
)
const search = useQueryState('search', queryString(''))
const waveFilter = useQueryState('waveId', queryString('ALL'))
const page = useQueryState('page', queryInt(1, 1))
const limit = useQueryState('limit', queryPageSize())
const filterOpen = ref(false)
const activeFilterCount = computed(() => (waveFilter.value !== 'ALL' ? 1 : 0))

const queryParams = computed(() => ({
  tab: tab.value,
  search: search.value.trim() || undefined,
  waveId: waveFilter.value === 'ALL' ? undefined : waveFilter.value,
  page: page.value,
  limit: limit.value,
}))

const service = useDecisionList(queryParams)
const rows = computed(() => service.queueQuery.data.value?.data ?? [])
const ctrl = useDecisionController(rows, service)

watch([tab, search, waveFilter], () => {
  page.value = 1
  ctrl.resetSelection()
})

const counts = computed(
  () =>
    service.queueQuery.data.value?.meta.counts ?? {
      waiting: 0,
      accepted: 0,
      rejected: 0,
    },
)

const columns = computed(() =>
  buildDecisionColumns({
    tab: tab.value,
    canDecide: canDecide.value,
    selected: ctrl.selected.value,
    allSelected: ctrl.allSelected.value,
    onToggle: ctrl.toggleRow,
    onToggleAll: ctrl.toggleAll,
    onView: (id) => void router.push(`/admin/applicants/${id}`),
    onAction: ctrl.openAction,
  }),
)

const loadError = computed(() =>
  service.queueQuery.isError.value
    ? extractAdmissionError(
        service.queueQuery.error.value,
        'Gagal memuat antrean keputusan.',
      )
    : null,
)
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Keputusan Penerimaan</CardTitle>
      </CardHeader>
      <CardContent
        variant="standard"
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto"
      >
        <DecisionTabsBar
          v-model="tab"
          :counts="counts"
        />
        <DecisionResultBanner
          :many-result="ctrl.manyResult.value"
          :selected-count="ctrl.selected.value.length"
          :show-selection-bar="canDecide && tab === 'waiting'"
          :acting="service.acting.value"
          @accept-many="ctrl.openAction('accept-many')"
        />
        <AdmissionLoadError
          v-if="loadError"
          :message="loadError"
          @retry="service.queueQuery.refetch()"
        />
        <DataTable
          v-else
          :columns="columns"
          :data="rows"
          :total-items="service.queueQuery.data.value?.meta.total ?? 0"
          :page="page"
          :page-size="limit"
          :is-loading="service.queueQuery.isLoading.value"
          mobile="cards"
          item-label="pendaftar"
          @update:page="page = $event"
          @update:page-size="(size) => ((limit = size), (page = 1))"
        >
          <template #filters>
            <WaveFilterSelect
              v-model="waveFilter"
              :waves="service.waves.value"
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
      title="Filter Keputusan"
      description="Saring antrean keputusan berdasarkan gelombang."
      :active-count="activeFilterCount"
      @reset="waveFilter = 'ALL'"
    >
      <WaveFilterSelect
        v-model="waveFilter"
        :waves="service.waves.value"
        full-width
      />
    </AdmissionFilterDialog>

    <DecisionActionDialog
      :kind="ctrl.actionKind.value"
      :row="ctrl.actionRow.value"
      :selected-count="ctrl.selected.value.length"
      :acting="service.acting.value"
      @close="ctrl.closeAction"
      @confirm="ctrl.confirmAction"
    />
  </div>
</template>
