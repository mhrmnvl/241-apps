<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import {
  DataTable,
  DataTableEmpty,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import { createCopyColumns } from '../components/copyColumns'
import CreateCopyDialog from '../components/CreateCopyDialog.vue'
import EditCopyDialog from '../components/EditCopyDialog.vue'
import TitleFormDialog from '../components/TitleFormDialog.vue'
import TitleSummaryCard from '../components/TitleSummaryCard.vue'
import { useTitleDetail } from '../composables/useTitleDetail'
import type {
  BookCopy,
  CreateCopyInput,
  UpdateCopyInput,
  UpdateTitleInput,
} from '../types'

const route = useRoute()
const router = useRouter()
const { can } = useRoleGuard()
const canManage = computed(() => can('library-catalog.manage'))
const titleId = computed(() => String(route.params.id ?? ''))

const {
  title,
  titlePending,
  titleError,
  refetchTitle,
  copies,
  copiesPending,
  copiesFailed,
  refetchCopies,
  categories,
  updateTitleMutation,
  createCopyMutation,
  updateCopyMutation,
  deleteCopyMutation,
} = useTitleDetail(titleId)

useBreadcrumbs(() => [
  { title: 'Katalog Buku', href: '/catalog' },
  { title: title.value?.title ?? 'Detail Judul' },
])

const editTitleOpen = ref(false)
const editTitleError = ref<string | null>(null)
const createCopyOpen = ref(false)
const createCopyError = ref<string | null>(null)
const editCopyOpen = ref(false)
const editingCopy = ref<BookCopy | null>(null)
const editCopyError = ref<string | null>(null)

function openEditTitle() {
  editTitleError.value = null
  editTitleOpen.value = true
}

function openCreateCopy() {
  createCopyError.value = null
  createCopyOpen.value = true
}

async function handleUpdateTitle(payload: {
  id: string
  data: UpdateTitleInput
}) {
  editTitleError.value = null
  try {
    await updateTitleMutation.mutateAsync(payload.data)
    editTitleOpen.value = false
  } catch (error: unknown) {
    editTitleError.value = readServiceError(error, 'Gagal memperbarui judul.')
  }
}

async function handleCreateCopy(payload: CreateCopyInput) {
  createCopyError.value = null
  try {
    await createCopyMutation.mutateAsync(payload)
    createCopyOpen.value = false
  } catch (error: unknown) {
    createCopyError.value = readServiceError(error, 'Gagal menambah eksemplar.')
  }
}

function openEditCopy(copy: BookCopy) {
  editingCopy.value = copy
  editCopyError.value = null
  editCopyOpen.value = true
}

async function handleUpdateCopy(payload: {
  id: string
  data: UpdateCopyInput
}) {
  editCopyError.value = null
  try {
    await updateCopyMutation.mutateAsync(payload)
    editCopyOpen.value = false
  } catch (error: unknown) {
    editCopyError.value = readServiceError(
      error,
      'Gagal memperbarui eksemplar.',
    )
  }
}

const columns = computed(() =>
  createCopyColumns({
    canManage: canManage.value,
    onEdit: openEditCopy,
    onDelete: (copy) => deleteCopyMutation.mutateAsync(copy.id),
  }),
)
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <TitleSummaryCard
      :title="title ?? null"
      :can-manage="canManage"
      :pending="titlePending"
      :error="titleError"
      @back="() => void router.push('/catalog')"
      @edit="openEditTitle"
      @add-copy="openCreateCopy"
      @retry="() => void refetchTitle()"
    >
      <DataTable
        mobile="cards"
        :columns="columns"
        :data="copies"
        :is-loading="copiesPending"
        hide-pagination
        hide-per-page
        item-label="eksemplar"
      >
        <template #empty>
          <ServiceUnavailable
            v-if="copiesFailed"
            subject="Daftar eksemplar"
            message="Terjadi kesalahan saat mengambil eksemplar buku ini."
            :retry="() => void refetchCopies()"
          />
          <DataTableEmpty
            v-else
            message="Belum ada eksemplar untuk judul buku ini."
          />
        </template>
      </DataTable>
    </TitleSummaryCard>

    <template v-if="title && canManage">
      <TitleFormDialog
        v-model:open="editTitleOpen"
        :editing="title"
        :categories="categories"
        :submitting="updateTitleMutation.isPending.value"
        :error-message="editTitleError"
        @update="handleUpdateTitle"
      />
      <CreateCopyDialog
        v-model:open="createCopyOpen"
        :submitting="createCopyMutation.isPending.value"
        :error-message="createCopyError"
        @submit="handleCreateCopy"
      />
      <EditCopyDialog
        v-model:open="editCopyOpen"
        :copy="editingCopy"
        :submitting="updateCopyMutation.isPending.value"
        :error-message="editCopyError"
        @submit="handleUpdateCopy"
      />
    </template>
  </div>
</template>
