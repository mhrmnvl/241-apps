<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { Plus } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { DataTable, DataTableEmpty } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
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
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { extractAcademicError } from '@/shared/api/errorMessage'
import type { DeleteActionCallbacks } from '@/shared/table'
import AcademicYearFormDialog from '../components/AcademicYearFormDialog.vue'
import { createAcademicYearColumns } from '../components/academicYearColumns'
import { useAcademicYears } from '../composables/useAcademicYears'
import type { AcademicYearFormValues } from '../schemas/academicYearSchema'
import type { AcademicYear } from '../types'

const { can } = useRoleGuard()
const {
  academicYears,
  isLoading,
  isError,
  isSaving,
  isToggling,
  refetch,
  saveAcademicYear,
  deleteAcademicYear,
  toggleAcademicYearStatus,
} = useAcademicYears()

const isFormOpen = ref(false)
const editingItem = ref<AcademicYear | null>(null)
const formError = ref<string | null>(null)
const confirmAction = ref<{
  type: 'activate' | 'deactivate'
  item: AcademicYear
} | null>(null)

function openCreate() {
  editingItem.value = null
  formError.value = null
  isFormOpen.value = true
}

function openEdit(academicYear: AcademicYear) {
  editingItem.value = academicYear
  formError.value = null
  isFormOpen.value = true
}

async function handleDelete(
  academicYear: AcademicYear,
  { closeAlert, setLoading }: DeleteActionCallbacks,
) {
  setLoading(true)
  const deleted = await deleteAcademicYear(academicYear.id)
  if (deleted) closeAlert()
  setLoading(false)
}

const tableColumns = computed(() =>
  createAcademicYearColumns({
    showActions: can('academic-years.update') || can('academic-years.delete'),
    canUpdate: can('academic-years.update'),
    canDelete: can('academic-years.delete'),
    onEdit: openEdit,
    onDelete: handleDelete,
    onActivate: (item) => {
      confirmAction.value = { type: 'activate', item }
    },
    onDeactivate: (item) => {
      confirmAction.value = { type: 'deactivate', item }
    },
  }),
)

async function handleSubmit(values: AcademicYearFormValues) {
  formError.value = null
  try {
    await saveAcademicYear(editingItem.value, values)
    isFormOpen.value = false
  } catch (error: unknown) {
    formError.value = extractAcademicError(
      error,
      'Gagal menyimpan tahun ajaran.',
    )
  }
}

async function handleConfirmAction() {
  if (!confirmAction.value) return
  const { type, item } = confirmAction.value
  await toggleAcademicYearStatus(type, item.id)
  confirmAction.value = null
}

watch(isFormOpen, (open) => {
  if (!open) {
    editingItem.value = null
    formError.value = null
  }
})
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col p-4 sm:p-6">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Tahun Ajaran</CardTitle>
        <Button
          v-if="can('academic-years.create')"
          type="button"
          @click="openCreate"
        >
          <Plus class="size-4" />
          Tambah
        </Button>
      </CardHeader>

      <CardContent
        class="flex min-h-0 flex-1 flex-col gap-4 overflow-auto px-4 pt-3 pb-4"
      >
        <Alert
          v-if="isError"
          variant="destructive"
          role="alert"
        >
          <AlertTitle>Gagal memuat data tahun ajaran</AlertTitle>
          <AlertDescription class="flex items-center justify-between gap-2">
            <span>Terjadi kesalahan saat mengambil daftar tahun ajaran.</span>
            <Button
              type="button"
              variant="outline"
              size="sm"
              @click="void refetch()"
            >
              Muat Ulang
            </Button>
          </AlertDescription>
        </Alert>

        <DataTable
          v-else
          mobile="cards"
          :columns="tableColumns"
          :data="academicYears"
          :is-loading="isLoading"
          item-label="tahun ajaran"
          filter-column="name"
          filter-placeholder="Cari tahun ajaran..."
        >
          <template #empty>
            <DataTableEmpty message="Belum ada data tahun ajaran terdaftar." />
          </template>
        </DataTable>

        <AcademicYearFormDialog
          v-if="can('academic-years.create') || can('academic-years.update')"
          v-model:open="isFormOpen"
          :edit-data="editingItem"
          :submitting="isSaving"
          :error-message="formError"
          @submit="handleSubmit"
        />
      </CardContent>
      <CardFooter plain />
    </Card>
  </div>

  <AlertDialog :open="Boolean(confirmAction)">
    <AlertDialogContent>
      <AlertDialogHeader>
        <AlertDialogTitle>
          {{
            confirmAction?.type === 'activate'
              ? 'Aktifkan Tahun Ajaran?'
              : 'Nonaktifkan Tahun Ajaran?'
          }}
        </AlertDialogTitle>
        <AlertDialogDescription>
          {{
            confirmAction?.type === 'activate'
              ? 'Mengaktifkan tahun ajaran ini akan menonaktifkan semua tahun ajaran lainnya. Lanjutkan?'
              : 'Apakah Anda yakin ingin menonaktifkan tahun ajaran ini?'
          }}
        </AlertDialogDescription>
      </AlertDialogHeader>
      <AlertDialogFooter>
        <AlertDialogCancel
          :disabled="isToggling"
          @click="confirmAction = null"
        >
          Batal
        </AlertDialogCancel>
        <AlertDialogAction
          :disabled="isToggling"
          @click="handleConfirmAction"
        >
          {{ isToggling ? 'Memproses...' : 'Ya, Lanjutkan' }}
        </AlertDialogAction>
      </AlertDialogFooter>
    </AlertDialogContent>
  </AlertDialog>
</template>
