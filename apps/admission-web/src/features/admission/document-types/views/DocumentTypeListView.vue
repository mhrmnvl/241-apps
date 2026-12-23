<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import type { TableColumn } from '@mts241alikhlash/ui'
import { AlertCircle, Plus } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { ActionCell, ConfirmDialog, DataTable } from '@mts241alikhlash/ui'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { computed, h, ref } from 'vue'
import DocumentTypeFormDialog from '../components/DocumentTypeFormDialog.vue'
import { useDocumentTypeList } from '../composables/useDocumentTypeList'
import type { DocumentTypeDto, DocumentTypeFormPayload } from '../types'

const { can } = useRoleGuard()
const canCreate = computed(() => can('admission-document-types.create'))
const canUpdate = computed(() => can('admission-document-types.update'))
const canDelete = computed(() => can('admission-document-types.delete'))

const { typesQuery, saveType, isSaving, removeType, isDeleting } =
  useDocumentTypeList()

const isFormOpen = ref(false)
const editing = ref<DocumentTypeDto | null>(null)
const pendingDelete = ref<DocumentTypeDto | null>(null)

function requirementLabel(item: DocumentTypeDto): string {
  if (item.requirement === 'LATER') {
    return item.lateDueMonths
      ? `Susulan · ${item.lateDueMonths} bln`
      : 'Susulan'
  }
  return item.requirement === 'REQUIRED' ? 'Wajib' : 'Opsional'
}

const columns = computed<TableColumn<DocumentTypeDto>[]>(() => [
  { accessorKey: 'name', header: 'Nama', meta: { strong: true } },
  {
    accessorKey: 'code',
    header: 'Kode',
    meta: { mobile: 'hide' },
    cell: ({ row }) =>
      h('span', { class: 'text-muted-foreground' }, row.original.code),
  },
  {
    id: 'requirement',
    header: 'Kewajiban',
    meta: { mobileValue: (row) => requirementLabel(row) },
    cell: ({ row }) =>
      h(
        Badge,
        {
          variant:
            row.original.requirement === 'OPTIONAL' ? 'secondary' : 'default',
        },
        () => requirementLabel(row.original),
      ),
  },
  {
    id: 'isActive',
    header: 'Status',
    meta: {
      align: 'center',
      mobileValue: (row) => (row.isActive ? 'Aktif' : 'Nonaktif'),
    },
    cell: ({ row }) =>
      h(
        Badge,
        { variant: row.original.isActive ? 'default' : 'secondary' },
        () => (row.original.isActive ? 'Aktif' : 'Nonaktif'),
      ),
  },
  ...(canUpdate.value || canDelete.value
    ? [
        {
          id: 'actions',
          header: 'Aksi',
          enableSorting: false,
          cell: ({ row }: { row: { original: DocumentTypeDto } }) =>
            h(ActionCell, {
              hideEdit: !canUpdate.value,
              hideDelete: !canDelete.value || row.original.documentCount > 0,
              onEdit: () => {
                editing.value = row.original
                isFormOpen.value = true
              },
              onDelete: () => {
                pendingDelete.value = row.original
              },
            }),
        },
      ]
    : []),
])

const loadError = computed(() =>
  typesQuery.isError.value
    ? readServiceError(
        typesQuery.error.value,
        'Gagal memuat jenis berkas.',
      )
    : null,
)

async function handleSave(payload: DocumentTypeFormPayload): Promise<void> {
  await saveType(editing.value?.id ?? null, payload)
  isFormOpen.value = false
}

async function confirmDelete(): Promise<void> {
  if (!pendingDelete.value) return
  await removeType(pendingDelete.value.id)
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
        <CardTitle size="lg">Jenis Berkas</CardTitle>
        <Button
          v-if="canCreate"
          class="shrink-0"
          @click="((editing = null), (isFormOpen = true))"
        >
          <Plus class="size-4" />
          Tambah Jenis Berkas
        </Button>
      </CardHeader>
      <CardContent
        variant="standard"
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto"
      >
        <Alert
          v-if="loadError"
          variant="destructive"
        >
          <AlertCircle class="size-4" />
          <AlertDescription class="flex items-center justify-between gap-3">
            <span>{{ loadError }}</span>
            <Button
              variant="outline"
              size="sm"
              @click="typesQuery.refetch()"
            >
              Coba lagi
            </Button>
          </AlertDescription>
        </Alert>
        <DataTable
          v-else
          :columns="columns"
          :data="typesQuery.data.value ?? []"
          :is-loading="typesQuery.isLoading.value"
          hide-pagination
          mobile="cards"
          item-label="jenis berkas"
        />
      </CardContent>
      <CardFooter plain />
    </Card>

    <DocumentTypeFormDialog
      v-model:open="isFormOpen"
      :document-type="editing"
      :is-saving="isSaving"
      @save="handleSave"
    />

    <ConfirmDialog
      :open="pendingDelete !== null"
      title="Hapus jenis berkas?"
      :description="`Jenis berkas “${pendingDelete?.name ?? ''}” belum pernah diunggah dan akan dihapus permanen.`"
      confirm-label="Hapus"
      :busy="isDeleting"
      destructive
      @update:open="!$event && (pendingDelete = null)"
      @confirm="confirmDelete"
    />
  </div>
</template>
