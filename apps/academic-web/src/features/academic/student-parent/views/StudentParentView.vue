<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, ref, watch } from 'vue'
import { Plus } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import {
  DataTable,
  DataTableEmpty,
  PageCard,
  SearchInput,
  SelectFilter,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import { watchDebounced } from '@vueuse/core'
import { toast } from 'vue-sonner'
import { PARENT_RELATION_OPTIONS } from '@/features/academic/parent'
import { createStudentParentColumns } from '../components/studentParentColumns'
import StudentParentFormDialog from '../components/StudentParentFormDialog.vue'
import { useStudentParents } from '../composables/useStudentParents'
import type { CreateStudentParentPayload, StudentParent } from '../types'

const RELATION_OPTIONS = [
  { value: 'all', label: 'Semua Hubungan' },
  ...PARENT_RELATION_OPTIONS,
]
const PRIMARY_OPTIONS = [
  { value: 'all', label: 'Semua Status Wali' },
  { value: 'true', label: 'Wali Utama' },
  { value: 'false', label: 'Bukan Wali Utama' },
]

const { can } = useRoleGuard()
const {
  items,
  totalItems,
  isLoading,
  isError,
  isFetching,
  refetch,
  students,
  parents,
  canReadStudents,
  canReadParents,
  page,
  pageSize,
  search,
  relation,
  isPrimary,
  isSaving,
  createRelation,
  updateRelation,
  deleteRelation,
} = useStudentParents()

const isFormOpen = ref(false)
const editingItem = ref<StudentParent | null>(null)
const formError = ref<string | null>(null)
const searchInput = ref(search.value)

watchDebounced(
  searchInput,
  (val) => {
    search.value = val
    page.value = 1
  },
  { debounce: 300 },
)

const columns = computed(() =>
  createStudentParentColumns({
    canReadPersonal: can('students.read-personal'),
    canUpdate: can('students.update'),
    canDelete: can('students.delete'),
    onEdit: (item) => {
      editingItem.value = item
      isFormOpen.value = true
    },
    onDelete: async (item, { closeAlert, setLoading }) => {
      setLoading(true)
      try {
        await deleteRelation(item.id)
        toast.success('Relasi orang tua berhasil dihapus.')
        closeAlert()
      } catch (err) {
        toast.error(readServiceError(err, 'Gagal menghapus relasi orang tua.'))
      } finally {
        setLoading(false)
      }
    },
  }),
)

async function handleSave(payload: CreateStudentParentPayload) {
  formError.value = null
  try {
    if (editingItem.value) {
      await updateRelation({
        id: editingItem.value.id,
        payload: {
          relation: payload.relation,
          isPrimary: payload.isPrimary,
        },
      })
      toast.success('Relasi orang tua berhasil diperbarui.')
    } else {
      await createRelation(payload)
      toast.success('Relasi orang tua berhasil ditambahkan.')
    }
    isFormOpen.value = false
  } catch (err) {
    formError.value = readServiceError(err, 'Gagal menyimpan relasi orang tua.')
  }
}

function handleRelationChange(value: string) {
  relation.value = value
  page.value = 1
}

function handlePrimaryChange(value: string) {
  isPrimary.value = value
  page.value = 1
}

watch(isFormOpen, (isOpen) => {
  if (!isOpen) {
    editingItem.value = null
    formError.value = null
  }
})
</script>

<template>
  <PageCard title="Relasi Siswa – Orang Tua">
    <template
      v-if="can('students.create')"
      #actions
    >
      <Button
        class="shrink-0"
        @click="isFormOpen = true"
      >
        <Plus class="size-4" />
        Tambah
      </Button>
    </template>

    <ServiceUnavailable
      v-if="isError"
      subject="Data relasi siswa dan orang tua"
      message="Terjadi kesalahan saat mengambil daftar relasi."
      :retry="() => void refetch()"
      :is-retrying="isFetching"
    />

    <DataTable
      v-else
      mobile="cards"
      :columns="columns"
      :data="items"
      :is-loading="isLoading"
      :total-items="totalItems"
      :page="page"
      :page-size="pageSize"
      item-label="relasi"
      @update:page="(p) => (page = p)"
      @update:page-size="
        (s) => {
          pageSize = s
          page = 1
        }
      "
    >
      <template #filters>
        <SelectFilter
          :model-value="relation"
          label="Hubungan"
          :options="RELATION_OPTIONS"
          @update:model-value="handleRelationChange"
        />
        <SelectFilter
          :model-value="isPrimary"
          label="Status Wali"
          :options="PRIMARY_OPTIONS"
          @update:model-value="handlePrimaryChange"
        />
      </template>
      <template #header-right>
        <SearchInput
          v-model="searchInput"
          label="Cari siswa atau orang tua"
        />
      </template>
      <template #empty>
        <DataTableEmpty
          message="Belum ada relasi siswa dan orang tua yang sesuai."
        />
      </template>
    </DataTable>

    <template #dialogs>
      <StudentParentFormDialog
        v-if="isFormOpen"
        v-model:open="isFormOpen"
        :edit-data="editingItem"
        :form-error="formError"
        :is-saving="isSaving"
        :students="students"
        :parents="parents"
        :can-read-students="canReadStudents"
        :can-read-parents="canReadParents"
        @save="handleSave"
      />
    </template>
  </PageCard>
</template>
