<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, ref, watch } from 'vue'
import { Plus } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import {
  AppCombobox,
  DataTable,
  DataTableEmpty,
  PageCard,
  SearchInput,
  ServiceUnavailable,
  type ComboboxOption,
} from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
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
  isError,
  isFetching,
  refetch,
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
  <PageCard title="Data Orang Tua">
    <template
      v-if="can('parents.create')"
      #actions
    >
      <Button
        class="shrink-0"
        @click="isModalOpen = true"
      >
        <Plus class="size-4" />
        Tambah
      </Button>
    </template>

    <ServiceUnavailable
      v-if="isError"
      subject="Data orang tua"
      message="Terjadi kesalahan saat mengambil daftar orang tua."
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
      item-label="orang tua"
      @update:page="(p) => (page = p)"
      @update:page-size="
        (s) => {
          pageSize = s
          page = 1
        }
      "
    >
      <template
        v-if="canReadOccupations"
        #filters
      >
        <FloatingLabelField
          label="Pekerjaan"
          class="w-fit min-w-44"
          floating
        >
          <AppCombobox
            :model-value="occupationId"
            :options="occupationFilterOptions"
            placeholder="Semua Pekerjaan"
            search-placeholder="Cari pekerjaan..."
            empty-text="Pekerjaan tidak ditemukan."
            @update:model-value="handleOccupationFilter"
          />
        </FloatingLabelField>
      </template>
      <template #header-right>
        <SearchInput
          v-model="searchInput"
          label="Cari orang tua"
        />
      </template>
      <template #empty>
        <DataTableEmpty message="Belum ada data orang tua yang sesuai." />
      </template>
    </DataTable>

    <template #dialogs>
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
    </template>
  </PageCard>
</template>
