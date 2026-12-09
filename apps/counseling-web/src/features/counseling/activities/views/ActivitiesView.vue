<script setup lang="ts">
import { computed } from 'vue'
import { useRouter } from 'vue-router'
import { Plus } from '@lucide/vue'
import { useAuthSession } from '@mts241alikhlash/platform/auth'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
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
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Arsip Kegiatan</CardTitle>
        <Button
          v-if="canManage"
          type="button"
          data-testid="add-activity-button"
          @click="openCreate"
        >
          <Plus aria-hidden="true" />
          Tambah Kegiatan
        </Button>
      </CardHeader>

      <CardContent
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto px-4 pt-2 pb-4"
      >
        <Alert
          v-if="isError"
          variant="destructive"
          role="alert"
        >
          <AlertTitle>Gagal memuat daftar arsip kegiatan</AlertTitle>
          <AlertDescription class="flex items-center justify-between gap-2">
            <span>Terjadi kesalahan saat mengambil data kegiatan.</span>
            <Button
              type="button"
              variant="outline"
              @click="() => void refetch()"
            >
              Muat Ulang
            </Button>
          </AlertDescription>
        </Alert>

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
      </CardContent>
      <CardFooter plain />
    </Card>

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
  </div>
</template>
