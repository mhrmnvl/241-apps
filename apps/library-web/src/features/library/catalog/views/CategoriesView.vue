<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, ref } from 'vue'
import { Plus } from '@lucide/vue'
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
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Kategori Buku</CardTitle>
        <Button
          type="button"
          data-testid="add-category-button"
          @click="openCreate"
        >
          <Plus aria-hidden="true" />
          Tambah
        </Button>
      </CardHeader>

      <CardContent
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto px-4 pt-2 pb-4"
      >
        <Alert
          v-if="isError"
          variant="destructive"
          role="alert"
        >
          <AlertTitle>Gagal memuat kategori buku</AlertTitle>
          <AlertDescription class="flex items-center justify-between gap-2">
            <span>Terjadi kesalahan saat mengambil daftar kategori.</span>
            <Button
              type="button"
              variant="outline"
              @click="() => void refetch()"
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
          :is-loading="isPending"
          hide-pagination
          hide-per-page
          item-label="kategori"
        >
          <template #empty>
            <DataTableEmpty message="Belum ada kategori buku terdaftar." />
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
