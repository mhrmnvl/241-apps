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
import { extractAdmissionError } from '@/shared/error'
import AdmissionConfirmDialog from '../../shared/components/AdmissionConfirmDialog.vue'
import AdmissionFilterDialog from '../../shared/components/AdmissionFilterDialog.vue'
import AdmissionLoadError from '../../shared/components/AdmissionLoadError.vue'
import AdmissionMobileFilterButton from '../../shared/components/AdmissionMobileFilterButton.vue'
import { admissionKeys } from '../../shared/queryKeys'
import { listWaves } from '../../waves/api/waveApi'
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
const limit = useQueryState('limit', queryInt(50, 1))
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

const wavesQuery = useQuery({
  queryKey: admissionKeys.waves.list({ limit: 100 }),
  queryFn: () => listWaves({ limit: 100 }),
  staleTime: 60_000,
})
const waves = computed(() => wavesQuery.data.value?.data ?? [])

const { listQuery, saveAnnouncement, isSaving, publish, remove, isActing } =
  useAnnouncementList(queryParams)

const isFormOpen = ref(false)
const selected = ref<AnnouncementDto | null>(null)
const pendingAction = ref<{
  kind: 'publish' | 'delete'
  item: AnnouncementDto
} | null>(null)

const columns = computed(() =>
  buildAnnouncementColumns({
    canUpdate: canUpdate.value,
    canDelete: canDelete.value,
    onEdit: (item) => ((selected.value = item), (isFormOpen.value = true)),
    onPublish: (item) => (pendingAction.value = { kind: 'publish', item }),
    onDelete: (item) => (pendingAction.value = { kind: 'delete', item }),
  }),
)

const loadError = computed(() =>
  listQuery.isError.value
    ? extractAdmissionError(
        listQuery.error.value,
        'Gagal memuat daftar pengumuman.',
      )
    : null,
)

async function handleSave(payload: AnnouncementFormPayload): Promise<void> {
  await saveAnnouncement(selected.value?.id ?? null, payload)
  isFormOpen.value = false
}

async function confirmPendingAction(): Promise<void> {
  const action = pendingAction.value
  if (!action) return
  await (action.kind === 'publish'
    ? publish(action.item.id)
    : remove(action.item.id))
  pendingAction.value = null
}
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Pengumuman PSB</CardTitle>
        <Button
          v-if="canCreate"
          class="shrink-0"
          @click="((selected = null), (isFormOpen = true))"
        >
          <Plus class="size-4" />
          Buat Pengumuman
        </Button>
      </CardHeader>
      <CardContent
        variant="standard"
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto"
      >
        <AdmissionLoadError
          v-if="loadError"
          :message="loadError"
          @retry="listQuery.refetch()"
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
      </CardContent>
      <CardFooter plain />
    </Card>

    <AdmissionFilterDialog
      v-model:open="filterOpen"
      title="Filter Pengumuman"
      description="Saring pengumuman berdasarkan status dan gelombang."
      :active-count="activeFilterCount"
      @reset="((statusFilter = 'ALL'), (waveFilter = 'ALL'))"
    >
      <AnnouncementFilterControls
        v-model:status-filter="statusFilter"
        v-model:wave-filter="waveFilter"
        :waves="waves"
        full-width
      />
    </AdmissionFilterDialog>

    <AnnouncementFormDialog
      v-model:open="isFormOpen"
      :announcement="selected"
      :waves="waves"
      :is-saving="isSaving"
      @save="handleSave"
    />

    <AdmissionConfirmDialog
      :open="pendingAction !== null"
      :title="
        pendingAction?.kind === 'publish'
          ? 'Terbitkan pengumuman?'
          : 'Hapus pengumuman?'
      "
      :description="
        pendingAction?.kind === 'publish'
          ? 'Pendaftar dalam cakupan pengumuman akan menerima notifikasi.'
          : 'Pengumuman ini akan dihapus permanen.'
      "
      :confirm-label="pendingAction?.kind === 'publish' ? 'Terbitkan' : 'Hapus'"
      :busy="isActing"
      @update:open="!$event && (pendingAction = null)"
      @confirm="confirmPendingAction"
    />
  </div>
</template>
