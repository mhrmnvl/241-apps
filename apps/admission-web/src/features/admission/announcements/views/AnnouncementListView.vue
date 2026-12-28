<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { useWaveOptions } from '../../waves/composables/useWaveOptions'
import { Plus } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import {
  ConfirmDialog,
  DataTable,
  FilterDialog,
  PageCard,
  SearchInput,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import {
  queryEnum,
  queryInt,
  queryPageSize,
  queryString,
  useQueryState,
} from '@mts241alikhlash/web-shared/composables/useQueryState'
import { computed, ref, watch } from 'vue'
import AdmissionMobileFilterButton from '../../shared/components/AdmissionMobileFilterButton.vue'
import { buildAnnouncementColumns } from '../components/AnnouncementColumns'
import AnnouncementFilterControls from '../components/AnnouncementFilterControls.vue'
import AnnouncementFormDialog from '../components/AnnouncementFormDialog.vue'
import { useAnnouncementList } from '../composables/useAnnouncementList'
import type { AnnouncementDto, AnnouncementFormPayload } from '../types'

const { can } = useRoleGuard()
const canCreate = computed(() => can('admission-announcements.create'))
const canUpdate = computed(() => can('admission-announcements.update'))
const canDelete = computed(() => can('admission-announcements.delete'))

const search = useQueryState('search', queryString(''))
const statusFilter = useQueryState(
  'isPublished',
  queryEnum(['ALL', 'true', 'false'] as const, 'ALL'),
)
const waveFilter = useQueryState('waveId', queryString('ALL'))
const page = useQueryState('page', queryInt(1, 1))
const limit = useQueryState('limit', queryPageSize())
const filterOpen = ref(false)
const activeFilterCount = computed(
  () =>
    (statusFilter.value !== 'ALL' ? 1 : 0) +
    (waveFilter.value !== 'ALL' ? 1 : 0),
)

watch([search, statusFilter, waveFilter], () => {
  page.value = 1
})

const queryParams = computed(() => ({
  search: search.value.trim() || undefined,
  isPublished:
    statusFilter.value === 'ALL' ? undefined : statusFilter.value === 'true',
  waveId: waveFilter.value === 'ALL' ? undefined : waveFilter.value,
  page: page.value,
  limit: limit.value,
}))

const waves = useWaveOptions()

const { listQuery, saveAnnouncement, isSaving, publish, remove, isPublishing } =
  useAnnouncementList(queryParams)

const isFormOpen = ref(false)
const selected = ref<AnnouncementDto | null>(null)
const pendingPublish = ref<AnnouncementDto | null>(null)

const columns = computed(() =>
  buildAnnouncementColumns({
    canUpdate: canUpdate.value,
    canDelete: canDelete.value,
    onEdit: (item) => ((selected.value = item), (isFormOpen.value = true)),
    onPublish: (item) => (pendingPublish.value = item),
    onDelete: (item) => remove(item.id),
  }),
)

const loadError = computed(() =>
  listQuery.isError.value
    ? readServiceError(listQuery.error.value, 'Gagal memuat daftar pengumuman.')
    : null,
)

async function handleSave(payload: AnnouncementFormPayload): Promise<void> {
  await saveAnnouncement(selected.value?.id ?? null, payload)
  isFormOpen.value = false
}

async function confirmPublish(): Promise<void> {
  if (!pendingPublish.value) return
  await publish(pendingPublish.value.id)
  pendingPublish.value = null
}
</script>

<template>
  <PageCard title="Pengumuman PPDB">
    <template #actions>
      <Button
        v-if="canCreate"
        class="shrink-0"
        @click="((selected = null), (isFormOpen = true))"
      >
        <Plus class="size-4" /> Buat Pengumuman
      </Button>
    </template>
    <ServiceUnavailable
      v-if="loadError"
      :message="loadError"
      :retry="() => void listQuery.refetch()"
      :is-retrying="listQuery.isFetching.value"
    />
    <DataTable
      v-else
      :columns="columns"
      :data="listQuery.data.value?.data ?? []"
      :total-items="listQuery.data.value?.meta.total ?? 0"
      :page="page"
      :page-size="limit"
      :is-loading="listQuery.isLoading.value"
      mobile="cards"
      item-label="pengumuman"
      @update:page="page = $event"
      @update:page-size="(size) => ((limit = size), (page = 1))"
    >
      <template #filters>
        <AnnouncementFilterControls
          v-model:status-filter="statusFilter"
          v-model:wave-filter="waveFilter"
          :waves="waves"
        />
      </template>
      <template #header-right>
        <SearchInput
          :model-value="search"
          class="sm:w-48"
          label="Cari pengumuman"
          @update:model-value="search = $event ?? ''"
        />
      </template>
      <template #mobile-toolbar>
        <SearchInput
          :model-value="search"
          class="w-full"
          label="Cari pengumuman"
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
    <template #dialogs>
      <FilterDialog
        v-model:open="filterOpen"
        title="Filter Pengumuman"
        description="Saring pengumuman berdasarkan status dan gelombang."
        @reset="((statusFilter = 'ALL'), (waveFilter = 'ALL'))"
      >
        <AnnouncementFilterControls
          v-model:status-filter="statusFilter"
          v-model:wave-filter="waveFilter"
          :waves="waves"
          full-width
        />
      </FilterDialog>
      <AnnouncementFormDialog
        v-model:open="isFormOpen"
        :announcement="selected"
        :waves="waves"
        :is-saving="isSaving"
        @save="handleSave"
      />
      <ConfirmDialog
        :open="pendingPublish !== null"
        title="Terbitkan pengumuman?"
        description="Pendaftar dalam cakupan pengumuman akan menerima notifikasi."
        confirm-label="Terbitkan"
        :busy="isPublishing"
        @update:open="!$event && (pendingPublish = null)"
        @confirm="confirmPublish"
      />
    </template>
  </PageCard>
</template>
