<script setup lang="ts">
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
import { computed, useId, watch } from 'vue'
import { useRouter } from 'vue-router'
import { extractAdmissionError } from '@/shared/error'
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
const waveId = useId()

const tab = useQueryState<DecisionTab>(
  'tab',
  queryEnum(['waiting', 'accepted', 'rejected'] as const, 'waiting'),
)
const search = useQueryState('search', queryString(''))
const waveFilter = useQueryState('waveId', queryString('ALL'))
const page = useQueryState('page', queryInt(1, 1))
const limit = useQueryState('limit', queryInt(10, 1))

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
  <div class="space-y-4 p-4 sm:p-6">
    <div>
      <h1 class="text-xl font-semibold">Keputusan Penerimaan</h1>
      <p class="text-sm text-muted-foreground">
        Terima atau tolak pendaftar yang sudah terverifikasi.
      </p>
    </div>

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

    <div
      v-if="loadError"
      role="alert"
      class="space-y-3 rounded-md border border-destructive/30 bg-destructive/5 p-4"
    >
      <p class="text-control text-destructive">{{ loadError }}</p>
      <Button
        variant="outline"
        size="sm"
        @click="service.queueQuery.refetch()"
      >
        Coba lagi
      </Button>
    </div>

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
                v-for="wave in service.waves.value"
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
