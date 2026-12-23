<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, ref, watch } from 'vue'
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
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
  type AcceptableValue,
} from '@mts241alikhlash/ui/select'
import { watchDebounced } from '@vueuse/core'
import { toast } from 'vue-sonner'
import { PARENT_RELATION_OPTIONS } from '@/features/academic/parent'
import { createStudentParentColumns } from '../components/studentParentColumns'
import StudentParentFormDialog from '../components/StudentParentFormDialog.vue'
import { useStudentParents } from '../composables/useStudentParents'
import type { CreateStudentParentPayload, StudentParent } from '../types'

const { can } = useRoleGuard()
const {
  items,
  totalItems,
  isLoading,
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

function handleRelationChange(val: AcceptableValue) {
  relation.value = typeof val === 'string' ? val : 'all'
  page.value = 1
}

function handlePrimaryChange(val: AcceptableValue) {
  isPrimary.value = typeof val === 'string' ? val : 'all'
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
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Relasi Siswa – Orang Tua</CardTitle>
        <Button
          v-if="can('students.create')"
          @click="isFormOpen = true"
        >
          <Plus class="size-4" />
          Tambah
        </Button>
      </CardHeader>

      <CardContent
        class="flex min-h-0 flex-1 flex-col gap-4 overflow-auto px-4 pt-2 pb-4"
      >
        <div class="flex flex-wrap items-center gap-3">
          <Select
            :model-value="relation"
            @update:model-value="handleRelationChange"
          >
            <SelectTrigger class="w-[170px]">
              <SelectValue placeholder="Semua Hubungan" />
            </SelectTrigger>
            <SelectContent>
              <SelectItem value="all">Semua Hubungan</SelectItem>
              <SelectItem
                v-for="opt in PARENT_RELATION_OPTIONS"
                :key="opt.value"
                :value="opt.value"
              >
                {{ opt.label }}
              </SelectItem>
            </SelectContent>
          </Select>

          <Select
            :model-value="isPrimary"
            @update:model-value="handlePrimaryChange"
          >
            <SelectTrigger class="w-[170px]">
              <SelectValue placeholder="Semua Status Wali" />
            </SelectTrigger>
            <SelectContent>
              <SelectItem value="all">Semua Status Wali</SelectItem>
              <SelectItem value="true">Wali Utama</SelectItem>
              <SelectItem value="false">Bukan Wali Utama</SelectItem>
            </SelectContent>
          </Select>
        </div>

        <DataTable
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
          <template #header-right>
            <SearchInput
              v-model="searchInput"
              label="Cari siswa atau orang tua"
            />
          </template>
        </DataTable>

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
      </CardContent>
      <CardFooter plain />
    </Card>
  </div>
</template>
