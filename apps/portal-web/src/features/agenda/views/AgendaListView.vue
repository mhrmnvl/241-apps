<script setup lang="ts">
import { computed } from 'vue'
import { Plus, Trash2 } from '@lucide/vue'
import { useRouter } from 'vue-router'
import { toast } from 'vue-sonner'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import {
  DataTable,
  DataTableEmpty,
  PageCard,
  SearchInput,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import {
  queryBoolean,
  queryInt,
  queryPageSize,
  queryString,
  useQueryState,
} from '@mts241alikhlash/web-shared/composables/useQueryState'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { createAgendaColumns } from '../components/agendaColumns'
import {
  useAgendaMutations,
  useAgendasListQuery,
} from '../composables/useAgenda'
import type { AgendaAdmin } from '../types'

const router = useRouter()
const { can } = useRoleGuard()

const page = useQueryState('page', queryInt(1))
const pageSize = useQueryState('limit', queryPageSize())
const search = useQueryState('search', queryString(''))
const includeDeleted = useQueryState('includeDeleted', queryBoolean(false))

const agendasQuery = useAgendasListQuery(
  computed(() => ({
    page: page.value,
    limit: pageSize.value,
    search: search.value.trim() || undefined,
    includeDeleted: includeDeleted.value,
  })),
)

const {
  publishMutation,
  unpublishMutation,
  archiveMutation,
  restoreMutation,
  deleteMutation,
} = useAgendaMutations()

const items = computed(() => agendasQuery.data.value?.data ?? [])
const total = computed(() => agendasQuery.data.value?.meta.total ?? 0)
const canCreate = computed(() => can('portal-agendas.create'))

async function handlePublish(agenda: AgendaAdmin) {
  try {
    await publishMutation.mutateAsync({
      id: agenda.id,
      body: { version: agenda.version },
    })
  } catch (error: unknown) {
    toast.error(readServiceError(error, 'Gagal menerbitkan agenda.'))
  }
}

const columns = computed(() =>
  createAgendaColumns({
    canUpdate: can('portal-agendas.update'),
    canPublish: can('portal-agendas.publish'),
    canDelete: can('portal-agendas.delete'),
    onEdit: (agenda: AgendaAdmin) =>
      void router.push({
        name: 'admin-agenda-edit',
        params: { id: agenda.id },
      }),
    onPublish: (agenda: AgendaAdmin) => void handlePublish(agenda),
    onUnpublish: (agenda: AgendaAdmin) =>
      unpublishMutation.mutate({
        id: agenda.id,
        body: { version: agenda.version },
      }),
    onArchive: (agenda: AgendaAdmin) =>
      archiveMutation.mutate({
        id: agenda.id,
        body: { version: agenda.version },
      }),
    onRestore: (agenda: AgendaAdmin) => restoreMutation.mutate(agenda.id),
    onDelete: (agenda: AgendaAdmin) => deleteMutation.mutateAsync(agenda.id),
  }),
)
</script>

<template>
  <PageCard title="Agenda">
    <template #actions>
      <div class="flex items-center gap-2">
        <Button
          type="button"
          :variant="includeDeleted ? 'default' : 'outline'"
          size="sm"
          @click="
            () => {
              includeDeleted = !includeDeleted
              page = 1
            }
          "
        >
          <Trash2 class="size-4" />
          Tempat sampah
        </Button>
        <Button
          v-if="canCreate"
          type="button"
          @click="void router.push({ name: 'admin-agenda-new' })"
        >
          <Plus aria-hidden="true" />
          Agenda Baru
        </Button>
      </div>
    </template>

    <ServiceUnavailable
      v-if="agendasQuery.isError.value"
      subject="Agenda"
      message="Terjadi kesalahan saat mengambil daftar agenda."
      :retry="() => void agendasQuery.refetch()"
      :is-retrying="agendasQuery.isFetching.value"
    />

    <DataTable
      v-else
      mobile="cards"
      :columns="columns"
      :data="items"
      :is-loading="agendasQuery.isPending.value"
      :total-items="total"
      :page="page"
      :page-size="pageSize"
      item-label="agenda"
      @update:page="page = $event"
      @update:page-size="
        (size) => {
          page = 1
          pageSize = size
        }
      "
    >
      <template #header-right>
        <SearchInput
          :model-value="search"
          label="Cari agenda"
          @update:model-value="
            (val) => {
              search = String(val ?? '')
              page = 1
            }
          "
        />
      </template>

      <template #empty>
        <DataTableEmpty message="Belum ada agenda madrasah." />
      </template>
    </DataTable>
  </PageCard>
</template>
