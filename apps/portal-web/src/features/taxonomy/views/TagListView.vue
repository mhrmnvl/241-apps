<script setup lang="ts">
import { computed, ref } from 'vue'
import { Plus } from '@lucide/vue'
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
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Tag</CardTitle>
        <Button
          v-if="canCreate"
          type="button"
          data-testid="add-tag-button"
          @click="openCreate"
        >
          <Plus aria-hidden="true" />
          Tambah Tag
        </Button>
      </CardHeader>

      <CardContent
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto px-4 pt-2 pb-4"
      >
        <SearchInput
          v-model="search"
          placeholder="Cari tag…"
          class="max-w-sm"
        />

        <Alert
          v-if="tagsQuery.isError.value"
          variant="destructive"
          role="alert"
        >
          <AlertTitle>Gagal memuat tag</AlertTitle>
          <AlertDescription class="flex items-center justify-between gap-2">
            <span>Terjadi kesalahan saat mengambil daftar tag.</span>
            <Button
              type="button"
              variant="outline"
              @click="() => void tagsQuery.refetch()"
            >
              Muat Ulang
            </Button>
          </AlertDescription>
        </Alert>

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
          <template #empty>
            <DataTableEmpty message="Belum ada tag konten." />
          </template>
        </DataTable>
      </CardContent>
      <CardFooter plain />
    </Card>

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
  </div>
</template>
