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
const waveId = useId()

const tab = useQueryState<EnrollmentTab>(
  'tab',
  queryEnum(['ready', 'held', 'done'] as const, 'ready'),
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
  <div class="space-y-4 p-4 sm:p-6">
    <EnrollmentHeader
      :can-compose="canCompose"
      :current-year="ctrl.currentYear.value"
      :sync-pending="service.syncPending.value"
      @open-nis-manage="ctrl.nisManageOpen.value = true"
    />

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
      @update:page-size="(size) => ((limit = size), (page = 1))"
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
