<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import type { DeleteActionCallbacks } from '@mts241alikhlash/ui'
import { computed, nextTick, ref } from 'vue'
import { FolderPlus, ListOrdered, Plus } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { UnsavedChangesDialog } from '@mts241alikhlash/platform/layout'
import {
  DataTable,
  DataTableEmpty,
  PageCard,
  SearchInput,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import SubjectFormDialog from '../components/SubjectFormDialog.vue'
import SubjectGroupFormDialog from '../components/SubjectGroupFormDialog.vue'
import { createSubjectColumns } from '../components/subjectColumns'
import { useSubjectGroups } from '../composables/useSubjectGroups'
import { useSubjectOrder } from '../composables/useSubjectOrder'
import { useSubjects } from '../composables/useSubjects'
import type { SubjectFormValues } from '../schemas/subjectSchema'
import {
  filterSubjectBlocks,
  toSubjectRows,
  type MoveDirection,
  type SubjectRow,
} from '../services/subjectBlocks'
import type { Subject, SubjectGroup } from '../types'

const { can } = useRoleGuard()
const canUpdate = computed(() => can('subjects.update'))
const search = ref('')

const {
  blocks,
  groups,
  isLoading,
  isError,
  isFetching,
  isSaving,
  refetch,
  saveSubject,
  deleteSubject,
} = useSubjects()
const { deleteGroup } = useSubjectGroups()
const order = useSubjectOrder(blocks)
const isMoving = computed(() => order.draft.value !== null)
const rows = computed(() =>
  toSubjectRows(
    order.draft.value ?? filterSubjectBlocks(blocks.value, search.value),
  ),
)

const isFormOpen = ref(false)
const editingItem = ref<Subject | null>(null)
const formError = ref<string | null>(null)
const isGroupFormOpen = ref(false)
const editingGroup = ref<SubjectGroup | null>(null)

function openForm(item: Subject | null) {
  editingItem.value = item
  formError.value = null
  isFormOpen.value = true
}

function openGroupForm(group: SubjectGroup | null) {
  editingGroup.value = group
  isGroupFormOpen.value = true
}

async function handleDelete(row: SubjectRow, callbacks: DeleteActionCallbacks) {
  if (row.group) return deleteGroup(row.group, callbacks)
  callbacks.setLoading(true)
  if (await deleteSubject(row.key, callbacks.setError)) callbacks.closeAlert()
  callbacks.setLoading(false)
}

async function handleMove(row: SubjectRow, direction: MoveDirection) {
  order.move(row.key, direction)
  await nextTick()
  document
    .querySelectorAll<HTMLElement>(`[data-move="${row.key}:${direction}"]`)
    .forEach((button) => button.focus())
}

const tableColumns = computed(() =>
  createSubjectColumns({
    isMoving: isMoving.value,
    canUpdate: canUpdate.value,
    canDelete: can('subjects.delete'),
    onMove: (row, direction) => void handleMove(row, direction),
    onEdit: (row) =>
      row.group ? openGroupForm(row.group) : openForm(row.subject),
    onDelete: handleDelete,
  }),
)

async function handleSubmit(values: SubjectFormValues) {
  formError.value = null
  try {
    await saveSubject(editingItem.value, values)
    isFormOpen.value = false
  } catch (error: unknown) {
    formError.value = readServiceError(error, 'Gagal menyimpan mata pelajaran.')
  }
}
</script>

<template>
  <PageCard
    title="Mata Pelajaran"
    subtitle="Urutan dan kelompok di halaman ini dipakai di rapor dan di situs."
  >
    <template
      v-if="can('subjects.create') && !isMoving"
      #actions
    >
      <Button
        type="button"
        class="shrink-0"
        @click="openForm(null)"
      >
        <Plus class="size-4" />
        Tambah
      </Button>
    </template>

    <ServiceUnavailable
      v-if="isError"
      subject="Data mata pelajaran"
      message="Terjadi kesalahan saat mengambil daftar mata pelajaran."
      :retry="() => void refetch()"
      :is-retrying="isFetching"
    />

    <DataTable
      v-else
      mobile="cards"
      :columns="tableColumns"
      :data="rows"
      :is-loading="isLoading"
      item-label="mata pelajaran"
      hide-per-page
      hide-pagination
    >
      <template
        v-if="!isMoving"
        #search
      >
        <SearchInput
          v-model="search"
          label="Cari mata pelajaran"
        />
      </template>
      <template
        v-if="canUpdate && !isMoving"
        #actions
      >
        <Button
          type="button"
          variant="outline"
          @click="openGroupForm(null)"
        >
          <FolderPlus class="size-4" />
          Tambah Kelompok
        </Button>
        <Button
          type="button"
          variant="outline"
          :disabled="Boolean(search.trim()) || rows.length === 0"
          :title="search.trim() ? 'Kosongkan pencarian dulu.' : undefined"
          @click="order.start"
        >
          <ListOrdered class="size-4" />
          Atur Urutan
        </Button>
      </template>
      <template #empty>
        <DataTableEmpty
          :message="
            search.trim()
              ? 'Tidak ada mata pelajaran yang cocok dengan pencarian.'
              : 'Belum ada data mata pelajaran terdaftar.'
          "
        />
      </template>
    </DataTable>

    <template
      v-if="isMoving"
      #footer
    >
      <Button
        type="button"
        variant="outline"
        :disabled="order.isSaving.value"
        @click="order.cancel"
      >
        Batal
      </Button>
      <Button
        type="button"
        :disabled="order.isSaving.value || !order.hasChanges.value"
        @click="order.save"
      >
        {{ order.isSaving.value ? 'Menyimpan...' : 'Simpan Urutan' }}
      </Button>
    </template>

    <template #dialogs>
      <SubjectFormDialog
        v-if="can('subjects.create') || canUpdate"
        v-model:open="isFormOpen"
        :edit-data="editingItem"
        :groups="groups"
        :submitting="isSaving"
        :error-message="formError"
        @submit="handleSubmit"
      />
      <SubjectGroupFormDialog
        v-if="canUpdate"
        v-model:open="isGroupFormOpen"
        :edit-data="editingGroup"
      />
      <UnsavedChangesDialog :has-changes="order.hasChanges.value" />
    </template>
  </PageCard>
</template>
