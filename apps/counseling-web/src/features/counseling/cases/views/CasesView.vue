<script setup lang="ts">
import { computed, ref } from 'vue'
import { useRouter } from 'vue-router'
import { Plus, X } from '@lucide/vue'
import { useAuthSession } from '@mts241alikhlash/platform/auth'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { extractCounselingError } from '@/shared/format'
import CaseFormDialog from '../components/CaseFormDialog.vue'
import CasesDataTable from '../components/CasesDataTable.vue'
import { createCasesColumns } from '../components/casesColumns'
import { useCases } from '../composables/useCases'
import type { CaseItem, CreateCaseInput, UpdateCaseInput } from '../types'

const router = useRouter()
const { hasPermission } = useAuthSession()
const canCreate = computed(() => hasPermission('counseling-cases.create'))
const canUpdate = computed(() => hasPermission('counseling-cases.update'))
const canDelete = computed(() => hasPermission('counseling-cases.delete'))

const {
  page,
  pageSize,
  search,
  category,
  status,
  semesterId,
  studentId,
  sort,
  cases,
  totalItems,
  isPending,
  isError,
  refetch,
  semesters,
  employees,
  createMutation,
  updateMutation,
  deleteMutation,
} = useCases()

const dialogOpen = ref(false)
const editing = ref<CaseItem | null>(null)
const formError = ref<string | null>(null)

const activeSemesterId = computed(() =>
  semesterId.value !== 'ALL' ? semesterId.value : undefined,
)

function openCreate() {
  editing.value = null
  formError.value = null
  dialogOpen.value = true
}

function openEdit(row: CaseItem) {
  editing.value = row
  formError.value = null
  dialogOpen.value = true
}

function openDetail(row: CaseItem) {
  void router.push(`/cases/${row.id}`)
}

function resetFilters() {
  category.value = 'ALL'
  status.value = 'ALL'
  semesterId.value = 'ALL'
  studentId.value = ''
}

async function handleCreate(payload: CreateCaseInput) {
  formError.value = null
  try {
    await createMutation.mutateAsync(payload)
    dialogOpen.value = false
  } catch (err: unknown) {
    formError.value = extractCounselingError(
      err,
      'Gagal membuka kasus konseling.',
    )
  }
}

async function handleUpdate(payload: { id: string; data: UpdateCaseInput }) {
  formError.value = null
  try {
    await updateMutation.mutateAsync(payload)
    dialogOpen.value = false
  } catch (err: unknown) {
    formError.value = extractCounselingError(
      err,
      'Gagal memperbarui kasus konseling.',
    )
  }
}

const columns = computed(() =>
  createCasesColumns({
    canUpdate: canUpdate.value,
    canDelete: canDelete.value,
    onView: openDetail,
    onEdit: openEdit,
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
        <CardTitle size="lg">Kasus Konseling</CardTitle>
        <Button
          v-if="canCreate"
          type="button"
          data-testid="add-case-button"
          @click="openCreate"
        >
          <Plus aria-hidden="true" />
          Buka Kasus
        </Button>
      </CardHeader>

      <CardContent
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto px-4 pt-2 pb-4"
      >
        <Badge
          v-if="studentId"
          variant="secondary"
          class="w-fit gap-2"
        >
          <span>Filter santri aktif</span>
          <button
            type="button"
            aria-label="Hapus filter santri"
            @click="studentId = ''"
          >
            <X class="size-3" />
          </button>
        </Badge>

        <Alert
          v-if="isError"
          variant="destructive"
          role="alert"
        >
          <AlertTitle>Gagal memuat daftar kasus konseling</AlertTitle>
          <AlertDescription class="flex items-center justify-between gap-2">
            <span>Terjadi kesalahan saat mengambil data kasus.</span>
            <Button
              type="button"
              variant="outline"
              @click="() => void refetch()"
            >
              Muat Ulang
            </Button>
          </AlertDescription>
        </Alert>

        <CasesDataTable
          v-else
          v-model:page="page"
          v-model:page-size="pageSize"
          v-model:sort="sort"
          v-model:search="search"
          v-model:category="category"
          v-model:status="status"
          v-model:semester-id="semesterId"
          :columns="columns"
          :cases="cases"
          :total-items="totalItems"
          :semesters="semesters"
          :is-loading="isPending"
          @row-click="openDetail"
          @reset-filters="resetFilters"
        />
      </CardContent>
      <CardFooter plain />
    </Card>

    <CaseFormDialog
      v-if="canCreate || canUpdate"
      v-model:open="dialogOpen"
      :editing="editing"
      :employees="employees"
      :default-student-id="studentId || undefined"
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
