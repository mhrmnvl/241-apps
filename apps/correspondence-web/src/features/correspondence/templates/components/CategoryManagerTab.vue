<script setup lang="ts">
import { computed, ref, useId } from 'vue'
import { Plus } from '@lucide/vue'
import { DataTable, DataTableEmpty, SearchInput } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import {
  type AcceptableValue,
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import type { LetterCategoryWithSequence } from '../types'
import { createCategoryColumns } from './categoryColumns'

const props = defineProps<{
  categories: LetterCategoryWithSequence[]
  selectedYear: number
  yearOptions: number[]
  isLoading: boolean
  isError: boolean
  canManage: boolean
  deleteCategory: (category: LetterCategoryWithSequence) => Promise<void>
}>()

const emit = defineEmits<{
  'update:year': [year: number]
  add: []
  edit: [category: LetterCategoryWithSequence]
  sequence: [category: LetterCategoryWithSequence]
  retry: []
}>()

const search = ref('')
const yearFilterId = useId()
const mobileYearFilterId = useId()

const filteredCategories = computed(() => {
  const keyword = search.value.trim().toLocaleLowerCase('id')
  if (!keyword) return props.categories
  return props.categories.filter(
    (item) =>
      item.code.toLocaleLowerCase('id').includes(keyword) ||
      item.name.toLocaleLowerCase('id').includes(keyword) ||
      (item.description ?? '').toLocaleLowerCase('id').includes(keyword),
  )
})

function handleYearChange(value: AcceptableValue): void {
  const parsed = Number(value)
  if (Number.isInteger(parsed) && parsed >= 2000) {
    emit('update:year', parsed)
  }
}

const columns = computed(() =>
  createCategoryColumns({
    selectedYear: props.selectedYear,
    canManage: props.canManage,
    onEdit: (category) => emit('edit', category),
    onSequence: (category) => emit('sequence', category),
    onDelete: props.deleteCategory,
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
      <AlertTitle>Gagal memuat kategori surat</AlertTitle>
      <AlertDescription class="flex items-center justify-between gap-2">
        <span>Terjadi gangguan saat mengambil daftar kategori surat.</span>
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
      :data="filteredCategories"
      :is-loading="isLoading"
      :page-size="25"
      item-label="kategori"
    >
      <template #filters>
        <FloatingLabelField
          label="Tahun Counter"
          :for="yearFilterId"
          class="w-fit min-w-32"
          floating
        >
          <Select
            :model-value="String(selectedYear)"
            @update:model-value="handleYearChange"
          >
            <SelectTrigger
              :id="yearFilterId"
              class="w-full"
            >
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              <SelectItem
                v-for="year in yearOptions"
                :key="year"
                :value="String(year)"
              >
                {{ year }}
              </SelectItem>
            </SelectContent>
          </Select>
        </FloatingLabelField>
      </template>

      <template
        v-if="canManage"
        #header-left
      >
        <Button
          type="button"
          data-testid="add-category-button"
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
          label="Cari kode atau nama kategori"
        />
      </template>

      <template #mobile-filter>
        <FloatingLabelField
          label="Tahun"
          :for="mobileYearFilterId"
          class="w-fit min-w-28"
          floating
        >
          <Select
            :model-value="String(selectedYear)"
            @update:model-value="handleYearChange"
          >
            <SelectTrigger
              :id="mobileYearFilterId"
              class="w-full"
            >
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              <SelectItem
                v-for="year in yearOptions"
                :key="year"
                :value="String(year)"
              >
                {{ year }}
              </SelectItem>
            </SelectContent>
          </Select>
        </FloatingLabelField>
      </template>

      <template #mobile-toolbar>
        <SearchInput
          v-model="search"
          class="w-full"
          label="Cari kode atau nama kategori"
        />
      </template>

      <template #empty>
        <DataTableEmpty
          :message="
            search
              ? 'Tidak ada kategori yang sesuai dengan pencarian.'
              : 'Belum ada kategori surat yang terdaftar.'
          "
        />
      </template>
    </DataTable>
  </div>
</template>
