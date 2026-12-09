<script setup lang="ts">
import { computed, ref } from 'vue'
import { useRouter } from 'vue-router'
import { Filter, Plus } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { DataTable, DataTableEmpty, SearchInput } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import LibraryFilterDialog from '@/shared/components/LibraryFilterDialog.vue'
import { extractLibraryError } from '@/shared/format'
import CatalogFilterControls from '../components/CatalogFilterControls.vue'
import { createTitleColumns } from '../components/titleColumns'
import TitleFormDialog from '../components/TitleFormDialog.vue'
import { useTitles } from '../composables/useTitles'
import type { BookTitle, CreateTitleInput, UpdateTitleInput } from '../types'

const router = useRouter()
const { can } = useRoleGuard()
const canManage = computed(() => can('library-catalog.manage'))
const {
  page,
  pageSize,
  search,
  categoryId,
  availableOnly,
  sort,
  titles,
  totalItems,
  isPending,
  isError,
  refetch,
  categories,
  createMutation,
  updateMutation,
  deleteMutation,
} = useTitles()

const filterOpen = ref(false)
const dialogOpen = ref(false)
const editing = ref<BookTitle | null>(null)
const formError = ref<string | null>(null)

function openDetail(item: BookTitle) {
  void router.push(`/catalog/${item.id}`)
}
function openCreate() {
  editing.value = null
  formError.value = null
  dialogOpen.value = true
}
function openEdit(item: BookTitle) {
  editing.value = item
  formError.value = null
  dialogOpen.value = true
}
function resetFilters() {
  categoryId.value = 'ALL'
  availableOnly.value = false
}

async function handleCreate(payload: CreateTitleInput) {
  formError.value = null
  try {
    await createMutation.mutateAsync(payload)
    dialogOpen.value = false
  } catch (error: unknown) {
    formError.value = extractLibraryError(error, 'Gagal menyimpan judul buku.')
  }
}

async function handleUpdate(payload: { id: string; data: UpdateTitleInput }) {
  formError.value = null
  try {
    await updateMutation.mutateAsync(payload)
    dialogOpen.value = false
  } catch (error: unknown) {
    formError.value = extractLibraryError(
      error,
      'Gagal memperbarui judul buku.',
    )
  }
}

const columns = computed(() =>
  createTitleColumns({
    canManage: canManage.value,
    onView: openDetail,
    onEdit: openEdit,
    onDelete: (item) => deleteMutation.mutateAsync(item.id),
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
        <CardTitle size="lg">Katalog Buku</CardTitle>
        <Button
          v-if="canManage"
          type="button"
          data-testid="add-title-button"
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
          <AlertTitle>Gagal memuat katalog buku</AlertTitle>
          <AlertDescription class="flex items-center justify-between gap-2">
            <span>Terjadi kesalahan saat mengambil daftar katalog.</span>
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
          :data="titles"
          :total-items="totalItems"
          :page="page"
          :page-size="pageSize"
          :sort="sort"
          :is-loading="isPending"
          item-label="judul"
          @update:page="page = $event"
          @update:page-size="pageSize = $event"
          @update:sort="sort = $event"
          @row-click="openDetail"
        >
          <template #filters>
            <CatalogFilterControls
              v-model:category-id="categoryId"
              v-model:available-only="availableOnly"
              :categories="categories"
              checkbox-id="available-only"
            />
          </template>

          <template #header-right>
            <SearchInput
              v-model="search"
              placeholder="Cari judul, pengarang, ISBN..."
              class="w-40"
            />
          </template>

          <template #mobile-filter>
            <Button
              type="button"
              variant="outline"
              class="shrink-0"
              @click="filterOpen = true"
            >
              <Filter aria-hidden="true" />
              Filter
            </Button>
          </template>

          <template #mobile-toolbar>
            <SearchInput
              v-model="search"
              placeholder="Cari judul, pengarang, ISBN..."
              class="w-full"
            />
          </template>

          <template #empty>
            <DataTableEmpty
              message="Belum ada judul buku yang sesuai filter."
            />
          </template>
        </DataTable>
      </CardContent>
      <CardFooter plain />
    </Card>

    <LibraryFilterDialog
      v-model:open="filterOpen"
      title="Filter Katalog"
      description="Saring daftar katalog menurut kategori dan ketersediaan."
      @reset="resetFilters"
    >
      <CatalogFilterControls
        v-model:category-id="categoryId"
        v-model:available-only="availableOnly"
        :categories="categories"
        checkbox-id="available-only-mobile"
        full-width
      />
    </LibraryFilterDialog>

    <TitleFormDialog
      v-if="canManage"
      v-model:open="dialogOpen"
      :editing="editing"
      :categories="categories"
      :submitting="
        createMutation.isPending.value || updateMutation.isPending.value
      "
      :error-message="formError"
      @create="handleCreate"
      @update="handleUpdate"
    />
  </div>
</template>
