<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import type { DeleteActionCallbacks } from '@mts241alikhlash/ui'
import { computed, ref, watch } from 'vue'
import { Plus } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import {
  ConfirmDialog,
  DataTable,
  DataTableEmpty,
  PageCard,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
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
  isFetching,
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
    formError.value = readServiceError(error, 'Gagal menyimpan tahun ajaran.')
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
  <PageCard title="Tahun Ajaran">
    <template
      v-if="can('academic-years.create')"
      #actions
    >
      <Button
        type="button"
        class="shrink-0"
        @click="openCreate"
      >
        <Plus class="size-4" />
        Tambah
      </Button>
    </template>

    <ServiceUnavailable
      v-if="isError"
      subject="Data tahun ajaran"
      message="Terjadi kesalahan saat mengambil daftar tahun ajaran."
      :retry="() => void refetch()"
      :is-retrying="isFetching"
    />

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

    <template #dialogs>
      <AcademicYearFormDialog
        v-if="can('academic-years.create') || can('academic-years.update')"
        v-model:open="isFormOpen"
        :edit-data="editingItem"
        :submitting="isSaving"
        :error-message="formError"
        @submit="handleSubmit"
      />

      <ConfirmDialog
        :open="Boolean(confirmAction)"
        :title="
          confirmAction?.type === 'activate'
            ? 'Aktifkan Tahun Ajaran?'
            : 'Nonaktifkan Tahun Ajaran?'
        "
        :description="
          confirmAction?.type === 'activate'
            ? 'Mengaktifkan tahun ajaran ini akan menonaktifkan semua tahun ajaran lainnya. Lanjutkan?'
            : 'Apakah Anda yakin ingin menonaktifkan tahun ajaran ini?'
        "
        :confirm-label="isToggling ? 'Memproses...' : 'Ya, Lanjutkan'"
        :busy="isToggling"
        @update:open="confirmAction = null"
        @confirm="handleConfirmAction"
      />
    </template>
  </PageCard>
</template>
