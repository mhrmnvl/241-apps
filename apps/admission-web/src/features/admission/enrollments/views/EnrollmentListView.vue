<script setup lang="ts">
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { DataTable, SearchInput } from '@mts241alikhlash/ui'
import { Card, CardContent, CardFooter } from '@mts241alikhlash/ui/card'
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
import { buildEnrollmentColumns } from '../components/EnrollmentColumns'
import EnrollmentDialogs from '../components/EnrollmentDialogs.vue'
import EnrollmentHeader from '../components/EnrollmentHeader.vue'
import EnrollmentTabsBar from '../components/EnrollmentTabsBar.vue'
import NisSyncRecoveryBanner from '../components/NisSyncRecoveryBanner.vue'
import { useEnrollmentController } from '../composables/useEnrollmentController'
import { useEnrollmentList } from '../composables/useEnrollmentList'
import type { EnrollmentTab } from '../types'

const MAX_PROCESS = 50
const router = useRouter()
const { can } = useRoleGuard()
const canProcess = computed(() => can('admission-enrollments.process'))
const canCompose = computed(() => can('admission-enrollments.nis'))

const tab = useQueryState<EnrollmentTab>(
  'tab',
  queryEnum(['ready', 'held', 'done'] as const, 'ready'),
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

const service = useEnrollmentList(queryParams)
const rows = computed(() => service.queueQuery.data.value?.data ?? [])
const years = computed(() => service.queueQuery.data.value?.meta.years ?? [])
const counts = computed(
  () =>
    service.queueQuery.data.value?.meta.counts ?? {
      ready: 0,
      held: 0,
      done: 0,
    },
)
const ctrl = useEnrollmentController(rows, years, service)

watch([tab, search, waveFilter], () => {
  page.value = 1
  ctrl.resetSelection()
})

const selectable = computed(() => tab.value !== 'done')

const columns = computed(() =>
  buildEnrollmentColumns({
    canProcess: canProcess.value,
    selectable: selectable.value,
    selected: ctrl.selected.value,
    allSelected: ctrl.allSelected.value,
    nisnInput: ctrl.nisnInput.value,
    grades: service.grades.value,
    onToggle: ctrl.toggleRow,
    onToggleAll: ctrl.toggleAll,
    onNisnChange: ctrl.setNisn,
    onView: (id) => void router.push(`/admin/applicants/${id}`),
    onOpenPlacement: (row) => {
      ctrl.placementRow.value = row
    },
  }),
)

const loadError = computed(() =>
  service.queueQuery.isError.value
    ? extractAdmissionError(
        service.queueQuery.error.value,
        'Gagal memuat antrean daftar ulang.',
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
      <EnrollmentHeader
        :can-compose="canCompose"
        :current-year="ctrl.currentYear.value"
        :sync-pending="service.syncPending.value"
        @open-nis-manage="ctrl.nisManageOpen.value = true"
      />
      <CardContent
        variant="standard"
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto"
      >
        <EnrollmentTabsBar
          v-model="tab"
          :counts="counts"
        />
        <NisSyncRecoveryBanner
          :sync-pending="service.syncPending.value"
          :process-result="ctrl.processResult.value"
          :selected-count="ctrl.selected.value.length"
          :max-process="MAX_PROCESS"
          :show-selection-bar="canProcess && selectable"
          :acting="service.acting.value"
          @retry-sync="ctrl.retrySync"
          @open-process="ctrl.processOpen.value = true"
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
      title="Filter Daftar Ulang"
      description="Saring antrean daftar ulang berdasarkan gelombang."
      :active-count="activeFilterCount"
      @reset="waveFilter = 'ALL'"
    >
      <WaveFilterSelect
        v-model="waveFilter"
        :waves="service.waves.value"
        full-width
      />
    </AdmissionFilterDialog>

    <EnrollmentDialogs
      v-model:year-id="ctrl.yearId.value"
      :process-open="ctrl.processOpen.value"
      :selected-count="ctrl.selected.value.length"
      :nisn-error="ctrl.nisnError.value"
      :placement-row="ctrl.placementRow.value"
      :grades="service.grades.value"
      :placement-year-locked="ctrl.placementYearLocked.value"
      :nis-manage-open="ctrl.nisManageOpen.value"
      :years="years"
      :current-year="ctrl.currentYear.value"
      :done-count="counts.done"
      :sync-pending="service.syncPending.value"
      :nis-open="ctrl.nisOpen.value"
      :nis-loading="ctrl.nisLoading.value"
      :nis-error="ctrl.nisError.value"
      :nis-preview="ctrl.nisPreview.value"
      :lock-open="ctrl.lockOpen.value"
      :acting="service.acting.value"
      @close-process="ctrl.processOpen.value = false"
      @confirm-process="ctrl.submitProcess"
      @close-placement="ctrl.placementRow.value = null"
      @save-placement="ctrl.savePlacement"
      @close-nis-manage="ctrl.nisManageOpen.value = false"
      @open-preview="ctrl.openPreview"
      @open-lock="ctrl.openLockDialog"
      @retry-sync="ctrl.retrySync"
      @close-nis="ctrl.nisOpen.value = false"
      @confirm-nis="ctrl.composeNis"
      @close-lock="ctrl.lockOpen.value = false"
      @confirm-lock="ctrl.confirmLock"
    />
  </div>
</template>
