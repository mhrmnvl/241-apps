<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, ref, watch } from 'vue'
import { Plus } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import {
  AppCombobox,
  DataTable,
  SearchInput,
  type ComboboxOption,
} from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import { watchDebounced } from '@vueuse/core'
import { toast } from 'vue-sonner'
import { createParentColumns } from '../components/parentColumns'
import ParentFormDialog from '../components/ParentFormDialog.vue'
import { useParents } from '../composables/useParents'
import type { CreateParentPayload, Parent, UpdateParentPayload } from '../types'

const { can } = useRoleGuard()
const {
  items,
  totalItems,
  isLoading,
  occupations,
  canReadOccupations,
  page,
  pageSize,
  search,
  occupationId,
  isSaving,
  createParent,
  updateParent,
  deleteParent,
} = useParents()

const isModalOpen = ref(false)
const editingItem = ref<Parent | null>(null)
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

const occupationFilterOptions = computed<ComboboxOption[]>(() => [
  { value: '', label: 'Semua Pekerjaan' },
  ...occupations.value.map((o) => ({ value: o.id, label: o.name })),
])

const canManage = computed(() => can('parents.create') || can('parents.update'))

const columns = computed(() =>
  createParentColumns({
    canReadPersonal: can('students.read-personal'),
    showActions: can('parents.update') || can('parents.delete'),
    canUpdate: can('parents.update'),
    canDelete: can('parents.delete'),
    onEdit: (item) => {
      editingItem.value = item
      isModalOpen.value = true
    },
    onDelete: async (item, { closeAlert, setLoading }) => {
      setLoading(true)
      try {
        await deleteParent(item.id)
        toast.success('Data orang tua berhasil dihapus.')
        closeAlert()
      } catch (err) {
        toast.error(readServiceError(err, 'Gagal menghapus data orang tua.'))
      } finally {
        setLoading(false)
      }
    },
  }),
)

async function save(write: () => Promise<Parent>, message: string) {
  formError.value = null
  try {
    await write()
    toast.success(message)
    isModalOpen.value = false
  } catch (err) {
    formError.value = readServiceError(err, 'Gagal menyimpan data orang tua.')
  }
}

const handleCreate = (payload: CreateParentPayload) =>
  save(() => createParent(payload), 'Data orang tua berhasil ditambahkan.')

function handleUpdate(payload: UpdateParentPayload) {
  const id = editingItem.value?.id
  if (!id) return
  return save(
    () => updateParent({ id, payload }),
    'Data orang tua berhasil diperbarui.',
  )
}

function handleOccupationFilter(value: string | null) {
  occupationId.value = value ?? ''
  page.value = 1
}

watch(isModalOpen, (isOpen) => {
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
        <CardTitle size="lg">Data Orang Tua</CardTitle>
        <Button
          v-if="can('parents.create')"
          @click="isModalOpen = true"
        >
          <Plus class="size-4" />
          Tambah
        </Button>
      </CardHeader>

      <CardContent
        class="flex min-h-0 flex-1 flex-col gap-4 overflow-auto px-4 pt-2 pb-4"
      >
        <div
          v-if="canReadOccupations"
          class="max-w-sm"
        >
          <FloatingLabelField
            label="Filter Pekerjaan"
            for="parent-occupation-filter"
            always-float
          >
            <AppCombobox
              id="parent-occupation-filter"
              :model-value="occupationId"
              :options="occupationFilterOptions"
              placeholder="Semua Pekerjaan"
              search-placeholder="Cari pekerjaan..."
              empty-text="Pekerjaan tidak ditemukan."
              @update:model-value="handleOccupationFilter"
            />
          </FloatingLabelField>
        </div>

        <DataTable
          :columns="columns"
          :data="items"
          :is-loading="isLoading"
          :total-items="totalItems"
          :page="page"
          :page-size="pageSize"
          item-label="orang tua"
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
              label="Cari orang tua"
            />
          </template>
        </DataTable>

        <ParentFormDialog
          v-if="canManage && isModalOpen"
          v-model:open="isModalOpen"
          :form-error="formError"
          :is-saving="isSaving"
          :edit-data="editingItem"
          :occupations="occupations"
          :can-read-occupations="canReadOccupations"
          @create="handleCreate"
          @update="handleUpdate"
        />
      </CardContent>
      <CardFooter plain />
    </Card>
  </div>
</template>
