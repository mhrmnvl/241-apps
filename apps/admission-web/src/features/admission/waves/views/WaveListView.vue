<script setup lang="ts">
import { Plus } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { DataTable, SearchInput } from '@mts241alikhlash/ui'
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from '@mts241alikhlash/ui/alert-dialog'
import { Button } from '@mts241alikhlash/ui/button'
import {
  queryEnum,
  queryInt,
  queryString,
  useQueryState,
} from '@mts241alikhlash/web-shared/composables/useQueryState'
import { computed, ref, watch } from 'vue'
import { extractAdmissionError } from '@/shared/error'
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
const limit = useQueryState('limit', queryInt(10, 1))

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
  <div class="space-y-4 p-4 sm:p-6">
    <div class="flex flex-wrap items-center justify-between gap-3">
      <div>
        <h1 class="text-xl font-semibold">Gelombang Pendaftaran</h1>
        <p class="text-sm text-muted-foreground">
          Kelola periode pendaftaran, kuota, dan biaya tiap gelombang.
        </p>
      </div>
      <Button
        v-if="canCreate"
        @click="
          () => {
            selectedWave = null
            isFormOpen = true
          }
        "
      >
        <Plus class="size-4" />
        Tambah Gelombang
      </Button>
    </div>

    <div
      v-if="loadError"
      role="alert"
      class="space-y-3 rounded-md border border-destructive/30 bg-destructive/5 p-4"
    >
      <p class="text-control text-destructive">{{ loadError }}</p>
      <Button
        variant="outline"
        size="sm"
        @click="wavesQuery.refetch()"
      >
        Coba lagi
      </Button>
    </div>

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
      @update:page-size="
        (size) => {
          limit = size
          page = 1
        }
      "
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
          class="sm:w-44"
          label="Cari gelombang"
          @update:model-value="search = $event ?? ''"
        />
      </template>
    </DataTable>

    <WaveFormDialog
      v-model:open="isFormOpen"
      :wave="selectedWave"
      :academic-years="academicYears"
      :is-saving="isSaving"
      @save="handleSave"
    />

    <AlertDialog
      :open="pendingDelete !== null"
      @update:open="!$event && (pendingDelete = null)"
    >
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>Hapus gelombang?</AlertDialogTitle>
          <AlertDialogDescription>
            Gelombang "{{ pendingDelete?.name }}" akan dihapus permanen.
          </AlertDialogDescription>
        </AlertDialogHeader>
        <AlertDialogFooter>
          <AlertDialogCancel :disabled="isDeleting">Batal</AlertDialogCancel>
          <AlertDialogAction
            :disabled="isDeleting"
            @click="confirmDelete"
          >
            Hapus
          </AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  </div>
</template>
