<script setup lang="ts">
import { computed, ref } from 'vue'
import { Plus } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import {
  DataTable,
  DataTableEmpty,
  PageCard,
  SearchInput,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { createTagColumns } from '../components/tagColumns'
import TagFormDialog from '../components/TagFormDialog.vue'
import { useTagMutations, useTagsQuery } from '../composables/useTaxonomy'
import type { CreateTagInput, PostTag, UpdateTagInput } from '../types'

const { can } = useRoleGuard()
const search = ref('')
const tagsQuery = useTagsQuery(search)
const { createMutation, updateMutation, deleteMutation } = useTagMutations()

const dialogOpen = ref(false)
const editing = ref<PostTag | null>(null)
const formError = ref<string | null>(null)

const canCreate = computed(() => can('portal-tags.create'))
const tags = computed(() => tagsQuery.data.value ?? [])

function openCreate() {
  editing.value = null
  formError.value = null
  dialogOpen.value = true
}

function openEdit(tag: PostTag) {
  editing.value = tag
  formError.value = null
  dialogOpen.value = true
}

async function handleCreate(payload: CreateTagInput) {
  formError.value = null
  try {
    await createMutation.mutateAsync(payload)
    dialogOpen.value = false
  } catch (error: unknown) {
    formError.value = readServiceError(error, 'Gagal menambah tag.')
  }
}

async function handleUpdate(payload: { id: string; data: UpdateTagInput }) {
  formError.value = null
  try {
    await updateMutation.mutateAsync(payload)
    dialogOpen.value = false
  } catch (error: unknown) {
    formError.value = readServiceError(error, 'Gagal memperbarui tag.')
  }
}

const columns = computed(() =>
  createTagColumns({
    canUpdate: can('portal-tags.update'),
    canDelete: can('portal-tags.delete'),
    onEdit: openEdit,
    onDelete: (tag) => deleteMutation.mutateAsync(tag.id),
  }),
)
</script>

<template>
  <PageCard title="Tag">
    <template #actions>
      <Button
        v-if="canCreate"
        type="button"
        data-testid="add-tag-button"
        @click="openCreate"
      >
        <Plus aria-hidden="true" />
        Tambah Tag
      </Button>
    </template>

    <ServiceUnavailable
      v-if="tagsQuery.isError.value"
      subject="Tag"
      message="Terjadi kesalahan saat mengambil daftar tag."
      :retry="() => void tagsQuery.refetch()"
      :is-retrying="tagsQuery.isFetching.value"
    />

    <DataTable
      v-else
      mobile="cards"
      :columns="columns"
      :data="tags"
      :is-loading="tagsQuery.isPending.value"
      hide-pagination
      hide-per-page
      item-label="tag"
    >
      <template #header-right>
        <SearchInput
          v-model="search"
          label="Cari tag"
        />
      </template>

      <template #empty>
        <DataTableEmpty message="Belum ada tag konten." />
      </template>
    </DataTable>

    <template #dialogs>
      <TagFormDialog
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
