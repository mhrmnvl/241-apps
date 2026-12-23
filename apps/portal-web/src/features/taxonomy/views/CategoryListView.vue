<script setup lang="ts">
import { computed, ref } from 'vue'
import { Plus } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { DataTable, DataTableEmpty } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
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
    formError.value = readServiceError(
      error,
      'Gagal memperbarui kategori.',
    )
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
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Kategori</CardTitle>
        <Button
          v-if="canCreate"
          type="button"
          data-testid="add-category-button"
          @click="openCreate"
        >
          <Plus aria-hidden="true" />
          Tambah Kategori
        </Button>
      </CardHeader>

      <CardContent
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto px-4 pt-2 pb-4"
      >
        <Alert
          v-if="categoriesQuery.isError.value"
          variant="destructive"
          role="alert"
        >
          <AlertTitle>Gagal memuat kategori</AlertTitle>
          <AlertDescription class="flex items-center justify-between gap-2">
            <span>Terjadi kesalahan saat mengambil daftar kategori.</span>
            <Button
              type="button"
              variant="outline"
              @click="() => void categoriesQuery.refetch()"
            >
              Muat Ulang
            </Button>
          </AlertDescription>
        </Alert>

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
      </CardContent>
      <CardFooter plain />
    </Card>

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
  </div>
</template>
