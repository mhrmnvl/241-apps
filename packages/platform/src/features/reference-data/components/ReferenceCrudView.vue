<script setup lang="ts">
import { computed, ref } from 'vue'
import { Plus } from '@lucide/vue'
import { toast } from 'vue-sonner'
import {
  DataTable,
  DataTableEmpty,
  PageCard,
  SearchInput,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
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
    isRetrying?: boolean
    codeLabel?: string
    codePlaceholder?: string
    codeMaxLength?: number
    hasStatus?: boolean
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
    codeLabel: undefined,
    codePlaceholder: '',
    codeMaxLength: 20,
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
    codeLabel: props.codeLabel,
    hasStatus: props.hasStatus,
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
  <PageCard :title="title">
    <template
      v-if="canCreate"
      #actions
    >
      <Button
        type="button"
        class="shrink-0"
        data-testid="reference-add-button"
        @click="openCreate"
      >
        <Plus class="size-4" />
        Tambah {{ singularLabel }}
      </Button>
    </template>

    <ServiceUnavailable
      v-if="isError"
      :subject="title"
      message="Terjadi kesalahan saat mengambil data."
      :retry="onRetry"
      :is-retrying="isRetrying"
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

    <template #dialogs>
      <ReferenceFormDialog
        v-model:open="dialogOpen"
        :editing="editing"
        :singular-label="singularLabel"
        :code-label="codeLabel"
        :code-placeholder="codePlaceholder"
        :code-max-length="codeMaxLength"
        :has-status="hasStatus"
        :name-label="nameLabel"
        :name-placeholder="namePlaceholder"
        :submitting="submitting"
        :error-message="formError"
        @submit="handleSubmit"
      />
    </template>
  </PageCard>
</template>
