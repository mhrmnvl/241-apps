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
import { useQuery } from '@tanstack/vue-query'
import { computed, ref, watch } from 'vue'
import { extractAdmissionError } from '@/shared/error'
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
const limit = useQueryState('limit', queryInt(10, 1))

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
    onEdit: (item) => {
      selected.value = item
      isFormOpen.value = true
    },
    onPublish: (item) => {
      pendingAction.value = { kind: 'publish', item }
    },
    onDelete: (item) => {
      pendingAction.value = { kind: 'delete', item }
    },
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
  if (!pendingAction.value) return
  if (pendingAction.value.kind === 'publish') {
    await publish(pendingAction.value.item.id)
  } else {
    await remove(pendingAction.value.item.id)
  }
  pendingAction.value = null
}
</script>

<template>
  <div class="space-y-4 p-4 sm:p-6">
    <div class="flex flex-wrap items-center justify-between gap-3">
      <div>
        <h1 class="text-xl font-semibold">Pengumuman PSB</h1>
        <p class="text-sm text-muted-foreground">
          Buat dan terbitkan pengumuman untuk calon santri.
        </p>
      </div>
      <Button
        v-if="canCreate"
        @click="
          () => {
            selected = null
            isFormOpen = true
          }
        "
      >
        <Plus class="size-4" />
        Buat Pengumuman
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
        @click="listQuery.refetch()"
      >
        Coba lagi
      </Button>
    </div>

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
      @update:page-size="
        (size) => {
          limit = size
          page = 1
        }
      "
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
          class="sm:w-44"
          label="Cari pengumuman"
          @update:model-value="search = $event ?? ''"
        />
      </template>
    </DataTable>

    <AnnouncementFormDialog
      v-model:open="isFormOpen"
      :announcement="selected"
      :waves="waves"
      :is-saving="isSaving"
      @save="handleSave"
    />

    <AlertDialog
      :open="pendingAction !== null"
      @update:open="!$event && (pendingAction = null)"
    >
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>
            {{
              pendingAction?.kind === 'publish'
                ? 'Terbitkan pengumuman?'
                : 'Hapus pengumuman?'
            }}
          </AlertDialogTitle>
          <AlertDialogDescription>
            {{
              pendingAction?.kind === 'publish'
                ? 'Pendaftar dalam cakupan pengumuman akan menerima notifikasi.'
                : 'Pengumuman ini akan dihapus permanen.'
            }}
          </AlertDialogDescription>
        </AlertDialogHeader>
        <AlertDialogFooter>
          <AlertDialogCancel :disabled="isActing">Batal</AlertDialogCancel>
          <AlertDialogAction
            :disabled="isActing"
            @click="confirmPendingAction"
          >
            {{ pendingAction?.kind === 'publish' ? 'Terbitkan' : 'Hapus' }}
          </AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  </div>
</template>
