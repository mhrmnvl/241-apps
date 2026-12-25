<script
  setup
  lang="ts"
  generic="TItem extends { id: string; name: string }, TCreate, TUpdate"
>
import { computed, h, ref, shallowRef } from 'vue'
import { Plus } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import {
  ActionCell,
  confirmedDelete,
  DataTable,
  DataTableEmpty,
  PageCard,
  SearchInput,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import type { TableColumn } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import { useReferenceCrud } from '../composables/useReferenceCrud'
import type { ReferenceResource } from '../composables/useReferenceCrud'

const props = defineProps<{
  title: string
  label: string
  resource: ReferenceResource<TItem, TCreate, TUpdate>
  detailColumns: TableColumn<TItem>[]
  isDeletable?: (item: TItem) => boolean
}>()

const { can } = useRoleGuard()
const crud = useReferenceCrud(props.resource, props.label)
const noun = props.label.toLowerCase()

const dialogOpen = ref(false)
const editing = shallowRef<TItem | null>(null)

function openDialog(item: TItem | null) {
  editing.value = item
  dialogOpen.value = true
}

async function closeAfter(run: () => Promise<TItem>) {
  try {
    await run()
    dialogOpen.value = false
  } catch {
    return
  }
}

function create(payload: TCreate) {
  return closeAfter(() => crud.createMutation.mutateAsync(payload))
}

function update(payload: { id: string; data: TUpdate }) {
  return closeAfter(() => crud.updateMutation.mutateAsync(payload))
}

const columns = computed<TableColumn<TItem>[]>(() => {
  const canUpdate = can('inventory-reference-data.update')
  const canDelete = can('inventory-reference-data.delete')
  const base: TableColumn<TItem>[] = [
    { id: 'no', header: 'No', cell: ({ row }) => row.index + 1 },
    ...props.detailColumns,
  ]
  if (!canUpdate && !canDelete) return base
  return [
    ...base,
    {
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      cell: ({ row: { original } }) =>
        h(ActionCell, {
          hideEdit: !canUpdate,
          hideDelete: !canDelete || props.isDeletable?.(original) === false,
          deleteTitle: `Hapus ${props.label}?`,
          deleteDescription: `Apakah Anda yakin ingin menghapus ${noun} "${original.name}"?`,
          onEdit: () => openDialog(original),
          onDelete: confirmedDelete(() =>
            crud.deleteMutation.mutateAsync(original.id),
          ),
        }),
    },
  ]
})
</script>

<template>
  <PageCard :title="title">
    <template
      v-if="can('inventory-reference-data.create')"
      #actions
    >
      <Button @click="openDialog(null)">
        <Plus class="size-4" />
        Tambah {{ label }}
      </Button>
    </template>

    <ServiceUnavailable
      v-if="crud.loadError.value"
      :subject="title"
      :message="crud.loadError.value"
      :retry="() => void crud.refetch()"
      :is-retrying="crud.isFetching.value"
    />

    <DataTable
      v-else
      mobile="cards"
      :columns="columns"
      :data="crud.items.value"
      :is-loading="crud.isPending.value"
      :item-label="noun"
    >
      <template #header-right>
        <SearchInput
          v-model="crud.search.value"
          :label="`Cari kode atau nama ${noun}`"
        />
      </template>
      <template #empty>
        <DataTableEmpty :message="`Belum ada ${noun} yang sesuai.`" />
      </template>
    </DataTable>

    <template #dialogs>
      <slot
        name="dialog"
        :open="dialogOpen"
        :set-open="(open: boolean) => (dialogOpen = open)"
        :item="editing"
        :items="crud.items.value"
        :is-saving="crud.isSaving.value"
        :create="create"
        :update="update"
      />
    </template>
  </PageCard>
</template>
