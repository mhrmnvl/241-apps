<script setup lang="ts">
import { Plus } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { ActionCell, DataTable } from '@mts241alikhlash/ui'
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
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import { computed, h, ref } from 'vue'
import { extractAdmissionError } from '@/shared/error'
import type { TableColumn } from '@/shared/table'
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
    ? extractAdmissionError(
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
  <div class="space-y-4 p-4 sm:p-6">
    <div class="flex flex-wrap items-center justify-between gap-3">
      <div>
        <h1 class="text-xl font-semibold">Jenis Berkas</h1>
        <p class="text-sm text-muted-foreground">
          Atur syarat dokumen wajib, susulan, dan opsional untuk pendaftar.
        </p>
      </div>
      <Button
        v-if="canCreate"
        @click="
          () => {
            editing = null
            isFormOpen = true
          }
        "
      >
        <Plus class="size-4" />
        Tambah Jenis Berkas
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
        @click="typesQuery.refetch()"
      >
        Coba lagi
      </Button>
    </div>

    <DataTable
      v-else
      :columns="columns"
      :data="typesQuery.data.value ?? []"
      :is-loading="typesQuery.isLoading.value"
      hide-pagination
      mobile="cards"
      item-label="jenis berkas"
    />

    <DocumentTypeFormDialog
      v-model:open="isFormOpen"
      :document-type="editing"
      :is-saving="isSaving"
      @save="handleSave"
    />

    <AlertDialog
      :open="pendingDelete !== null"
      @update:open="!$event && (pendingDelete = null)"
    >
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>Hapus jenis berkas?</AlertDialogTitle>
          <AlertDialogDescription>
            Jenis berkas "{{ pendingDelete?.name }}" belum pernah diunggah dan
            akan dihapus permanen.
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
