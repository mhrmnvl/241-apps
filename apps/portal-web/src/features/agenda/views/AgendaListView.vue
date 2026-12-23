<script setup lang="ts">
import { computed } from 'vue'
import { Plus } from '@lucide/vue'
import { useRouter } from 'vue-router'
import { toast } from 'vue-sonner'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { DataTable, DataTableEmpty, SearchInput } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import {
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

const agendasQuery = useAgendasListQuery(
  computed(() => ({
    page: page.value,
    limit: pageSize.value,
    search: search.value.trim() || undefined,
  })),
)

const { publishMutation, unpublishMutation, deleteMutation } =
  useAgendaMutations()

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
    onDelete: (agenda: AgendaAdmin) => deleteMutation.mutateAsync(agenda.id),
  }),
)
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Agenda</CardTitle>
        <Button
          v-if="canCreate"
          type="button"
          @click="void router.push({ name: 'admin-agenda-new' })"
        >
          <Plus aria-hidden="true" />
          Agenda Baru
        </Button>
      </CardHeader>

      <CardContent
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto px-4 pt-2 pb-4"
      >
        <SearchInput
          :model-value="search"
          placeholder="Cari agenda…"
          class="max-w-sm"
          @update:model-value="
            (val) => {
              search = String(val ?? '')
              page = 1
            }
          "
        />

        <Alert
          v-if="agendasQuery.isError.value"
          variant="destructive"
          role="alert"
        >
          <AlertTitle>Gagal memuat agenda</AlertTitle>
          <AlertDescription class="flex items-center justify-between gap-2">
            <span>Terjadi kesalahan saat mengambil daftar agenda.</span>
            <Button
              type="button"
              variant="outline"
              @click="() => void agendasQuery.refetch()"
            >
              Muat Ulang
            </Button>
          </AlertDescription>
        </Alert>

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
          <template #empty>
            <DataTableEmpty message="Belum ada agenda madrasah." />
          </template>
        </DataTable>
      </CardContent>
      <CardFooter plain />
    </Card>
  </div>
</template>
