<script setup lang="ts">
import { computed, ref } from 'vue'
import { Filter, Plus } from '@lucide/vue'
import { DataTable, DataTableEmpty, SearchInput } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import CorrespondenceFilterDialog from '@/shared/components/CorrespondenceFilterDialog.vue'
import type {
  LetterCategoryWithSequence,
  LetterLayoutType,
  LetterTemplate,
} from '../types'
import { createTemplateColumns } from './templateColumns'
import TemplateFilterControls from './TemplateFilterControls.vue'

const props = defineProps<{
  templates: LetterTemplate[]
  categories: LetterCategoryWithSequence[]
  isLoading: boolean
  isError: boolean
  canManage: boolean
  deleteTemplate: (template: LetterTemplate) => Promise<void>
}>()

const emit = defineEmits<{
  add: []
  edit: [template: LetterTemplate]
  duplicate: [template: LetterTemplate]
  retry: []
}>()

const categoryFilter = ref<string>('ALL')
const layoutFilter = ref<'ALL' | LetterLayoutType>('ALL')
const search = ref('')
const filterOpen = ref(false)

const categoriesById = computed(
  () => new Map(props.categories.map((cat) => [cat.id, cat])),
)

function categoryLabel(categoryId: string): string {
  const cat = categoriesById.value.get(categoryId)
  return cat ? `${cat.code} — ${cat.name}` : '-'
}

const filteredTemplates = computed(() => {
  const keyword = search.value.trim().toLocaleLowerCase('id')
  return props.templates.filter((item) => {
    if (
      categoryFilter.value !== 'ALL' &&
      item.categoryId !== categoryFilter.value
    ) {
      return false
    }
    if (
      layoutFilter.value !== 'ALL' &&
      item.layoutType !== layoutFilter.value
    ) {
      return false
    }
    if (!keyword) return true
    return (
      item.name.toLocaleLowerCase('id').includes(keyword) ||
      item.defaultSubject.toLocaleLowerCase('id').includes(keyword)
    )
  })
})

const activeFiltersCount = computed(() => {
  let count = 0
  if (categoryFilter.value !== 'ALL') count += 1
  if (layoutFilter.value !== 'ALL') count += 1
  return count
})

function resetFilters(): void {
  categoryFilter.value = 'ALL'
  layoutFilter.value = 'ALL'
  search.value = ''
}

const columns = computed(() =>
  createTemplateColumns({
    canManage: props.canManage,
    categoryLabel,
    onEdit: (template) => emit('edit', template),
    onDuplicate: (template) => emit('duplicate', template),
    onDelete: props.deleteTemplate,
  }),
)
</script>

<template>
  <div class="space-y-4">
    <Alert
      v-if="isError"
      variant="destructive"
      role="alert"
    >
      <AlertTitle>Gagal memuat daftar template</AlertTitle>
      <AlertDescription class="flex items-center justify-between gap-2">
        <span>Terjadi gangguan saat mengambil data template surat.</span>
        <Button
          type="button"
          variant="outline"
          @click="emit('retry')"
        >
          Muat Ulang
        </Button>
      </AlertDescription>
    </Alert>

    <DataTable
      v-else
      mobile="cards"
      :columns="columns"
      :data="filteredTemplates"
      :is-loading="isLoading"
      :page-size="25"
      item-label="template"
    >
      <template #filters>
        <TemplateFilterControls
          v-model:category-filter="categoryFilter"
          v-model:layout-filter="layoutFilter"
          :categories="categories"
          inline
        />
      </template>

      <template
        v-if="canManage"
        #header-left
      >
        <Button
          type="button"
          data-testid="add-template-button"
          @click="emit('add')"
        >
          <Plus aria-hidden="true" />
          Tambah
        </Button>
      </template>

      <template #header-right>
        <SearchInput
          v-model="search"
          class="sm:w-44"
          label="Cari nama atau perihal template"
        />
      </template>

      <template #mobile-filter>
        <Button
          type="button"
          variant="outline"
          class="relative shrink-0"
          @click="filterOpen = true"
        >
          <Filter aria-hidden="true" />
          Filter
          <span
            v-if="activeFiltersCount"
            class="absolute -top-1.5 -right-1.5 flex size-4 items-center justify-center rounded-full bg-primary text-xs text-primary-foreground"
          >
            {{ activeFiltersCount }}
          </span>
        </Button>
      </template>

      <template #mobile-toolbar>
        <SearchInput
          v-model="search"
          class="w-full"
          label="Cari nama atau perihal template"
        />
      </template>

      <template #empty>
        <DataTableEmpty
          :message="
            activeFiltersCount || search
              ? 'Tidak ada template yang sesuai dengan filter.'
              : 'Belum ada template surat yang terdaftar.'
          "
        >
          <Button
            v-if="activeFiltersCount || search"
            type="button"
            variant="outline"
            @click="resetFilters"
          >
            Atur Ulang Filter
          </Button>
        </DataTableEmpty>
      </template>
    </DataTable>

    <CorrespondenceFilterDialog
      v-model:open="filterOpen"
      title="Filter Template Surat"
      description="Saring template berdasarkan kategori dan tata letak surat."
      @reset="resetFilters"
    >
      <TemplateFilterControls
        v-model:category-filter="categoryFilter"
        v-model:layout-filter="layoutFilter"
        :categories="categories"
      />
    </CorrespondenceFilterDialog>
  </div>
</template>
