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
  queryPageSize,
  queryString,
  useQueryState,
} from '@mts241alikhlash/web-shared/composables/useQueryState'
import { computed, ref, watch } from 'vue'
import { extractAdmissionError } from '@/shared/error'
import AdmissionConfirmDialog from '../../shared/components/AdmissionConfirmDialog.vue'
import AdmissionFilterDialog from '../../shared/components/AdmissionFilterDialog.vue'
import AdmissionLoadError from '../../shared/components/AdmissionLoadError.vue'
import AdmissionMobileFilterButton from '../../shared/components/AdmissionMobileFilterButton.vue'
import { useAcademicYears } from '../../shared/composables/useAcademicYears'
import { buildWaveColumns } from '../components/WaveColumns'
import WaveFilterControls from '../components/WaveFilterControls.vue'
import WaveFormDialog from '../components/WaveFormDialog.vue'
import { useWaveList } from '../composables/useWaveList'
import type { WaveFormPayload, WaveSummaryDto } from '../types'

const { can } = useRoleGuard()
const canCreate = computed(() => can('admission-waves.create'))
const canUpdate = computed(() => can('admission-waves.update'))
const canDelete = computed(() => can('admission-waves.delete'))

const search = useQueryState('search', queryString(''))
const yearFilter = useQueryState('academicYearId', queryString('ALL'))
const statusFilter = useQueryState(
  'isActive',
  queryEnum(['ALL', 'true', 'false'] as const, 'ALL'),
)
const page = useQueryState('page', queryInt(1, 1))
const limit = useQueryState('limit', queryPageSize())
const filterOpen = ref(false)
const activeFilterCount = computed(
  () =>
    (yearFilter.value !== 'ALL' ? 1 : 0) +
    (statusFilter.value !== 'ALL' ? 1 : 0),
)

watch([search, yearFilter, statusFilter], () => {
  page.value = 1
})

const queryParams = computed(() => ({
  search: search.value.trim() || undefined,
  academicYearId: yearFilter.value === 'ALL' ? undefined : yearFilter.value,
  isActive:
    statusFilter.value === 'ALL' ? undefined : statusFilter.value === 'true',
  page: page.value,
  limit: limit.value,
}))

const academicYearsQuery = useAcademicYears()
const academicYears = computed(() =>
  [...(academicYearsQuery.data.value ?? [])].sort((a, b) =>
    b.name.localeCompare(a.name),
  ),
)

const { wavesQuery, saveWave, isSaving, removeWave, isDeleting } =
  useWaveList(queryParams)

const isFormOpen = ref(false)
const selectedWave = ref<WaveSummaryDto | null>(null)
const pendingDelete = ref<WaveSummaryDto | null>(null)

const columns = computed(() =>
  buildWaveColumns({
    canUpdate: canUpdate.value,
    canDelete: canDelete.value,
    onEdit: (wave) => {
      selectedWave.value = wave
      isFormOpen.value = true
    },
    onDelete: (wave) => {
      pendingDelete.value = wave
    },
  }),
)

const loadError = computed(() =>
  wavesQuery.isError.value
    ? extractAdmissionError(
        wavesQuery.error.value,
        'Gagal memuat daftar gelombang.',
      )
    : null,
)

async function handleSave(payload: WaveFormPayload): Promise<void> {
  await saveWave(selectedWave.value?.id ?? null, payload)
  isFormOpen.value = false
}

async function confirmDelete(): Promise<void> {
  if (!pendingDelete.value) return
  await removeWave(pendingDelete.value.id)
  pendingDelete.value = null
}
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Gelombang Pendaftaran</CardTitle>
        <Button
          v-if="canCreate"
          class="shrink-0"
          @click="((selectedWave = null), (isFormOpen = true))"
        >
          <Plus class="size-4" />
          Tambah Gelombang
        </Button>
      </CardHeader>
      <CardContent
        variant="standard"
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto"
      >
        <AdmissionLoadError
          v-if="loadError"
          :message="loadError"
          @retry="wavesQuery.refetch()"
        />
        <DataTable
          v-else
          :columns="columns"
          :data="wavesQuery.data.value?.data ?? []"
          :total-items="wavesQuery.data.value?.meta.total ?? 0"
          :page="page"
          :page-size="limit"
          :is-loading="wavesQuery.isLoading.value"
          mobile="cards"
          item-label="gelombang"
          @update:page="page = $event"
          @update:page-size="(size) => ((limit = size), (page = 1))"
        >
          <template #filters>
            <WaveFilterControls
              v-model:year-filter="yearFilter"
              v-model:status-filter="statusFilter"
              :academic-years="academicYears"
            />
          </template>
          <template #header-right>
            <SearchInput
              :model-value="search"
              class="sm:w-48"
              label="Cari gelombang"
              @update:model-value="search = $event ?? ''"
            />
          </template>
          <template #mobile-toolbar>
            <SearchInput
              :model-value="search"
              class="w-full"
              label="Cari gelombang"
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
      title="Filter Gelombang"
      description="Saring gelombang berdasarkan tahun ajaran dan status."
      :active-count="activeFilterCount"
      @reset="((yearFilter = 'ALL'), (statusFilter = 'ALL'))"
    >
      <WaveFilterControls
        v-model:year-filter="yearFilter"
        v-model:status-filter="statusFilter"
        :academic-years="academicYears"
        full-width
      />
    </AdmissionFilterDialog>

    <WaveFormDialog
      v-model:open="isFormOpen"
      :wave="selectedWave"
      :academic-years="academicYears"
      :is-saving="isSaving"
      @save="handleSave"
    />

    <AdmissionConfirmDialog
      :open="pendingDelete !== null"
      title="Hapus gelombang?"
      :description="`Gelombang &quot;${pendingDelete?.name ?? ''}&quot; akan dihapus permanen.`"
      confirm-label="Hapus"
      :busy="isDeleting"
      @update:open="!$event && (pendingDelete = null)"
      @confirm="confirmDelete"
    />
  </div>
</template>
