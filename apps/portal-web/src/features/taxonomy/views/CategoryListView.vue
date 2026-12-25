<script setup lang="ts">
import { computed, ref } from 'vue'
import { Plus } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import {
  DataTable,
  DataTableEmpty,
  PageCard,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { createCategoryColumns } from '../components/categoryColumns'
import CategoryFormDialog from '../components/CategoryFormDialog.vue'
import {
  useCategoriesQuery,
  useCategoryMutations,
} from '../composables/useTaxonomy'
import type {
  CreateCategoryInput,
  PostCategory,
  UpdateCategoryInput,
} from '../types'

const { can } = useRoleGuard()
const categoriesQuery = useCategoriesQuery()
const { createMutation, updateMutation, deleteMutation } =
  useCategoryMutations()

const dialogOpen = ref(false)
const editing = ref<PostCategory | null>(null)
const formError = ref<string | null>(null)

const canCreate = computed(() => can('portal-categories.create'))
const categories = computed(() => categoriesQuery.data.value ?? [])

function openCreate() {
  editing.value = null
  formError.value = null
  dialogOpen.value = true
}

function openEdit(category: PostCategory) {
  editing.value = category
  formError.value = null
  dialogOpen.value = true
}

async function handleCreate(payload: CreateCategoryInput) {
  formError.value = null
  try {
    await createMutation.mutateAsync(payload)
    dialogOpen.value = false
  } catch (error: unknown) {
    formError.value = readServiceError(error, 'Gagal menambah kategori.')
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
    canUpdate: can('portal-categories.update'),
    canDelete: can('portal-categories.delete'),
    onEdit: openEdit,
    onDelete: (category) => deleteMutation.mutateAsync(category.id),
  }),
)
</script>

<template>
  <PageCard title="Kategori">
    <template #actions>
      <Button
        v-if="canCreate"
        type="button"
        data-testid="add-category-button"
        @click="openCreate"
      >
        <Plus aria-hidden="true" />
        Tambah Kategori
      </Button>
    </template>

    <ServiceUnavailable
      v-if="categoriesQuery.isError.value"
      subject="Kategori"
      message="Terjadi kesalahan saat mengambil daftar kategori."
      :retry="() => void categoriesQuery.refetch()"
      :is-retrying="categoriesQuery.isFetching.value"
    />

    <DataTable
      v-else
      mobile="cards"
      :columns="columns"
      :data="categories"
      :is-loading="categoriesQuery.isPending.value"
      hide-pagination
      hide-per-page
      item-label="kategori"
    >
      <template #empty>
        <DataTableEmpty message="Belum ada kategori konten." />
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
