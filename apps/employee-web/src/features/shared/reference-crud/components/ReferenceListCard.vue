<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import type { DeleteActionCallbacks } from '@mts241alikhlash/ui'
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
import type {
  ReferenceCreatePayload,
  ReferenceRecord,
  ReferenceUpdatePayload,
} from '../types'
import { createReferenceColumns } from './referenceColumns'
import ReferenceCodeNameDialog from './ReferenceCodeNameDialog.vue'

const props = withDefaults(
  defineProps<{
    title: string
    singularLabel: string
    itemLabel: string
    codeLabel: string
    codePlaceholder?: string
    codeMaxLength?: number
    nameLabel: string
    namePlaceholder?: string
    items: ReferenceRecord[]
    totalItems: number
    page: number
    pageSize: number
    search: string
    isLoading: boolean
    errorMessage: string | null
    canCreate: boolean
    canUpdate: boolean
    canDelete: boolean
    onRetry: () => void
    onCreate: (payload: ReferenceCreatePayload) => Promise<void>
    onUpdate: (input: {
      id: string
      data: ReferenceUpdatePayload
    }) => Promise<void>
    onDelete: (id: string) => Promise<void>
  }>(),
  {
    codePlaceholder: '',
    codeMaxLength: 30,
    namePlaceholder: '',
  },
)

const emit = defineEmits<{
  'update:page': [value: number]
  'update:pageSize': [value: number]
  'update:search': [value: string]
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

async function handleSubmit(payload: ReferenceCreatePayload) {
  submitting.value = true
  formError.value = null
  try {
    if (editing.value) {
      await props.onUpdate({
        id: editing.value.id,
        data: { name: payload.name },
      })
      toast.success(`${props.singularLabel} berhasil diperbarui`)
    } else {
      await props.onCreate(payload)
      toast.success(`${props.singularLabel} berhasil ditambahkan`)
    }
    dialogOpen.value = false
  } catch (error: unknown) {
    formError.value = readServiceError(
      error,
      `Gagal menyimpan ${props.singularLabel.toLowerCase()}`,
    )
  } finally {
    submitting.value = false
  }
}

async function handleDelete(
  item: ReferenceRecord,
  callbacks: DeleteActionCallbacks,
) {
  callbacks.setLoading(true)
  try {
    await props.onDelete(item.id)
    toast.success(`Berhasil menghapus ${props.singularLabel.toLowerCase()}`)
    callbacks.closeAlert()
  } catch (error: unknown) {
    toast.error(
      readServiceError(
        error,
        `Gagal menghapus ${props.singularLabel.toLowerCase()}`,
      ),
    )
  } finally {
    callbacks.setLoading(false)
  }
}

const columns = computed(() =>
  createReferenceColumns({
    codeLabel: props.codeLabel,
    nameLabel: props.nameLabel,
    singularLabel: props.singularLabel,
    canUpdate: props.canUpdate,
    canDelete: props.canDelete,
    onEdit: openEdit,
    onDelete: handleDelete,
  }),
)
</script>

<template>
  <PageCard :title="title">
    <template #actions>
      <Button
        v-if="canCreate"
        type="button"
        size="sm"
        data-testid="reference-create-button"
        @click="openCreate"
      >
        <Plus class="size-4" />
        Tambah {{ singularLabel }}
      </Button>
    </template>

    <div class="space-y-4">
      <ServiceUnavailable
        v-if="errorMessage"
        :message="errorMessage"
        :retry="onRetry"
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
        <template #header-right>
          <SearchInput
            :model-value="search"
            :label="`Cari ${singularLabel.toLowerCase()}`"
            @update:model-value="emit('update:search', $event ?? '')"
          />
        </template>
        <template #empty>
          <DataTableEmpty
            :message="`Belum ada data ${singularLabel.toLowerCase()} terdaftar.`"
          />
        </template>
      </DataTable>
    </div>

    <template #dialogs>
      <ReferenceCodeNameDialog
        v-model:open="dialogOpen"
        :editing="editing"
        :singular-label="singularLabel"
        :code-label="codeLabel"
        :code-placeholder="codePlaceholder"
        :code-max-length="codeMaxLength"
        :name-label="nameLabel"
        :name-placeholder="namePlaceholder"
        :submitting="submitting"
        :error-message="formError"
        @submit="handleSubmit"
      />
    </template>
  </PageCard>
</template>
