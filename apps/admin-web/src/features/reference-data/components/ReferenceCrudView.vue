<script setup lang="ts">
import { computed, ref } from 'vue'
import { Plus } from '@lucide/vue'
import { toast } from 'vue-sonner'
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
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import type { ReferenceFormPayload, ReferenceRecord } from '../types'
import { createReferenceColumns } from './referenceColumns'
import ReferenceFormDialog from './ReferenceFormDialog.vue'

const props = withDefaults(
  defineProps<{
    title: string
    singularLabel: string
    itemLabel: string
    items: ReferenceRecord[]
    isLoading: boolean
    isError?: boolean
    showCode?: boolean
    codeLabel?: string
    codePlaceholder?: string
    nameLabel?: string
    namePlaceholder?: string
    canCreate: boolean
    canUpdate: boolean
    canDelete: boolean
    totalItems?: number
    page?: number
    pageSize?: number
    searchValue?: string
    onRetry?: () => void
    onCreate: (payload: ReferenceFormPayload) => Promise<void>
    onUpdate: (input: {
      id: string
      data: ReferenceFormPayload
    }) => Promise<void>
    onDelete: (id: string) => Promise<void>
  }>(),
  {
    isError: false,
    showCode: false,
    codeLabel: 'Kode',
    codePlaceholder: '',
    nameLabel: 'Nama',
    namePlaceholder: '',
  },
)

const emit = defineEmits<{
  'update:page': [page: number]
  'update:pageSize': [pageSize: number]
  'update:searchValue': [search: string]
}>()

const dialogOpen = ref(false)
const editing = ref<ReferenceRecord | null>(null)
const submitting = ref(false)
const formError = ref<string | null>(null)

function openCreate() {
  editing.value = null
  formError.value = null
  dialogOpen.value = true
}

function openEdit(item: ReferenceRecord) {
  editing.value = item
  formError.value = null
  dialogOpen.value = true
}

async function handleSubmit(payload: ReferenceFormPayload) {
  submitting.value = true
  formError.value = null
  try {
    if (editing.value) {
      await props.onUpdate({ id: editing.value.id, data: payload })
      toast.success(`${props.singularLabel} berhasil diperbarui.`)
    } else {
      await props.onCreate(payload)
      toast.success(`${props.singularLabel} berhasil ditambahkan.`)
    }
    dialogOpen.value = false
  } catch (error: unknown) {
    formError.value = readServiceError(
      error,
      `Gagal menyimpan ${props.singularLabel.toLowerCase()}.`,
    )
  } finally {
    submitting.value = false
  }
}

async function handleDelete(item: ReferenceRecord) {
  try {
    await props.onDelete(item.id)
    toast.success(`${props.singularLabel} berhasil dihapus.`)
  } catch (error: unknown) {
    toast.error(
      readServiceError(
        error,
        `Gagal menghapus ${props.singularLabel.toLowerCase()}.`,
      ),
    )
    throw error
  }
}

const columns = computed(() =>
  createReferenceColumns({
    showCode: props.showCode,
    codeLabel: props.codeLabel,
    nameLabel: props.nameLabel,
    singularLabel: props.singularLabel,
    canUpdate: props.canUpdate,
    canDelete: props.canDelete,
    onEdit: openEdit,
    onDelete: handleDelete,
  }),
)

const searchModel = computed({
  get: () => props.searchValue ?? '',
  set: (value: string) => emit('update:searchValue', value),
})
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col p-4 sm:p-6">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">{{ title }}</CardTitle>
        <Button
          v-if="canCreate"
          type="button"
          data-testid="reference-add-button"
          @click="openCreate"
        >
          <Plus class="size-4" />
          Tambah
        </Button>
      </CardHeader>

      <CardContent
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto px-4 pt-3 pb-4"
      >
        <Alert
          v-if="isError"
          variant="destructive"
          role="alert"
        >
          <AlertTitle>Gagal memuat {{ title.toLowerCase() }}</AlertTitle>
          <AlertDescription class="flex items-center justify-between gap-2">
            <span>Terjadi kesalahan saat mengambil data.</span>
            <Button
              v-if="onRetry"
              type="button"
              variant="outline"
              size="sm"
              @click="onRetry"
            >
              Muat Ulang
            </Button>
          </AlertDescription>
        </Alert>

        <DataTable
          v-else
          mobile="cards"
          :columns="columns"
          :data="items"
          :is-loading="isLoading"
          :total-items="totalItems"
          :page="page"
          :page-size="pageSize"
          :item-label="itemLabel"
          @update:page="emit('update:page', $event)"
          @update:page-size="emit('update:pageSize', $event)"
        >
          <template
            v-if="searchValue !== undefined"
            #header-right
          >
            <SearchInput
              v-model="searchModel"
              :label="`Cari ${singularLabel.toLowerCase()}`"
            />
          </template>
          <template #empty>
            <DataTableEmpty
              :message="`Belum ada data ${singularLabel.toLowerCase()} terdaftar.`"
            />
          </template>
        </DataTable>
      </CardContent>
      <CardFooter plain />
    </Card>

    <ReferenceFormDialog
      v-model:open="dialogOpen"
      :editing="editing"
      :singular-label="singularLabel"
      :show-code="showCode"
      :code-label="codeLabel"
      :code-placeholder="codePlaceholder"
      :name-label="nameLabel"
      :name-placeholder="namePlaceholder"
      :submitting="submitting"
      :error-message="formError"
      @submit="handleSubmit"
    />
  </div>
</template>
