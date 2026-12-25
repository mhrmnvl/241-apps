<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, ref } from 'vue'
import { Plus } from '@lucide/vue'
import {
  DataTable,
  DataTableEmpty,
  PageCard,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import { createCategoryColumns } from '../components/categoryColumns'
import CategoryFormDialog from '../components/CategoryFormDialog.vue'
import { useCategories } from '../composables/useCategories'
import type {
  BookCategory,
  CreateCategoryInput,
  UpdateCategoryInput,
} from '../types'

const {
  categories,
  isPending,
  isError,
  refetch,
  createMutation,
  updateMutation,
  deleteMutation,
} = useCategories()

const dialogOpen = ref(false)
const editing = ref<BookCategory | null>(null)
const formError = ref<string | null>(null)

function openCreate() {
  editing.value = null
  formError.value = null
  dialogOpen.value = true
}

function openEdit(cat: BookCategory) {
  editing.value = cat
  formError.value = null
  dialogOpen.value = true
}

async function handleCreate(payload: CreateCategoryInput) {
  formError.value = null
  try {
    await createMutation.mutateAsync(payload)
    dialogOpen.value = false
  } catch (error: unknown) {
    formError.value = readServiceError(error, 'Gagal menyimpan kategori.')
  }
}

async function handleUpdate(payload: {
  id: string
  data: UpdateCategoryInput
}) {
  formError.value = null
  try {
    await updateMutation.mutateAsync(payload)
    dialogOpen.value = false
  } catch (error: unknown) {
    formError.value = readServiceError(error, 'Gagal memperbarui kategori.')
  }
}

const columns = computed(() =>
  createCategoryColumns({
    onEdit: openEdit,
    onDelete: (cat) => deleteMutation.mutateAsync(cat.id),
  }),
)
</script>

<template>
  <PageCard title="Kategori Buku">
    <template #actions>
      <Button
        type="button"
        data-testid="add-category-button"
        @click="openCreate"
      >
        <Plus aria-hidden="true" />
        Tambah
      </Button>
    </template>

    <ServiceUnavailable
      v-if="isError"
      subject="Kategori buku"
      message="Terjadi kesalahan saat mengambil daftar kategori."
      :retry="() => void refetch()"
    />

    <DataTable
      v-else
      mobile="cards"
      :columns="columns"
      :data="categories"
      :is-loading="isPending"
      hide-pagination
      hide-per-page
      item-label="kategori"
    >
      <template #empty>
        <DataTableEmpty message="Belum ada kategori buku terdaftar." />
      </template>
    </DataTable>

    <template #dialogs>
      <CategoryFormDialog
        v-model:open="dialogOpen"
        :editing="editing"
        :submitting="
          createMutation.isPending.value || updateMutation.isPending.value
        "
        :error-message="formError"
        @create="handleCreate"
        @update="handleUpdate"
      />
    </template>
  </PageCard>
</template>
