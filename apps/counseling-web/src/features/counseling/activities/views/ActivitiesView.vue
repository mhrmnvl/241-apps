<script setup lang="ts">
import { PageCard, ServiceUnavailable } from '@mts241alikhlash/ui'
import { computed } from 'vue'
import { useRouter } from 'vue-router'
import { Plus } from '@lucide/vue'
import { useAuthSession } from '@mts241alikhlash/platform/auth'
import { Button } from '@mts241alikhlash/ui/button'
import ActivitiesDataTable from '../components/ActivitiesDataTable.vue'
import ActivityFormDialog from '../components/ActivityFormDialog.vue'
import { createActivitiesColumns } from '../components/activitiesColumns'
import { useActivities } from '../composables/useActivities'
import { useActivityDialogs } from '../composables/useActivityDialogs'
import type { Activity } from '../types'

const router = useRouter()
const { hasPermission } = useAuthSession()
const canManage = computed(() => hasPermission('counseling-activities.manage'))

const {
  page,
  pageSize,
  search,
  category,
  semesterId,
  status,
  sort,
  activities,
  totalItems,
  isPending,
  isError,
  refetch,
  semesters,
  employees,
  createMutation,
  updateMutation,
  deleteMutation,
} = useActivities()

const {
  formOpen,
  isEditMode,
  loadingEdit,
  editLoadError,
  editing,
  formError,
  openCreate,
  openEdit,
  handleCreate,
  handleUpdate,
} = useActivityDialogs({
  create: (payload) => createMutation.mutateAsync(payload),
  update: (payload) => updateMutation.mutateAsync(payload),
})

const activeSemesterId = computed(() =>
  semesterId.value !== 'ALL' ? semesterId.value : undefined,
)

function openDetail(row: Activity) {
  void router.push(`/activities/${row.id}`)
}

function resetFilters() {
  category.value = 'ALL'
  semesterId.value = 'ALL'
  status.value = 'ALL'
}

const columns = computed(() =>
  createActivitiesColumns({
    canManage: canManage.value,
    onView: openDetail,
    onEdit: (row) => void openEdit(row),
    onDelete: (row) => deleteMutation.mutateAsync(row.id),
  }),
)
</script>

<template>
  <PageCard title="Arsip Kegiatan">
    <template #actions>
      <Button
        v-if="canManage"
        type="button"
        data-testid="add-activity-button"
        @click="openCreate"
      >
        <Plus aria-hidden="true" />
        Tambah Kegiatan
      </Button>
    </template>

    <ServiceUnavailable
      v-if="isError"
      subject="Daftar arsip kegiatan"
      message="Terjadi kesalahan saat mengambil data kegiatan."
      :retry="() => void refetch()"
    />

    <ActivitiesDataTable
      v-else
      v-model:page="page"
      v-model:page-size="pageSize"
      v-model:sort="sort"
      v-model:search="search"
      v-model:category="category"
      v-model:semester-id="semesterId"
      v-model:status="status"
      :columns="columns"
      :activities="activities"
      :total-items="totalItems"
      :semesters="semesters"
      :is-loading="isPending"
      @row-click="openDetail"
      @reset-filters="resetFilters"
    />

    <template #dialogs>
      <ActivityFormDialog
        v-if="canManage"
        v-model:open="formOpen"
        :editing="editing"
        :is-edit-mode="isEditMode"
        :loading="loadingEdit"
        :load-error="editLoadError"
        :semesters="semesters"
        :employees="employees"
        :default-semester-id="activeSemesterId"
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
