<script setup lang="ts">
import { computed } from 'vue'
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
import GatePassesDataTable from '../components/GatePassesDataTable.vue'
import GatePassesDialogs from '../components/GatePassesDialogs.vue'
import { createGatePassesColumns } from '../components/gatePassesColumns'
import { useGatePassDialogs } from '../composables/useGatePassDialogs'
import { useGatePasses } from '../composables/useGatePasses'

const { hasPermission } = useAuthSession()
const canManage = computed(() => hasPermission('counseling-gate-passes.manage'))

const {
  page,
  pageSize,
  search,
  direction,
  status,
  classroomId,
  semesterId,
  passDate,
  studentId,
  sort,
  gatePasses,
  totalItems,
  isPending,
  isError,
  refetch,
  classrooms,
  semesters,
  schoolProfile,
  createMutation,
  updateMutation,
  deleteMutation,
} = useGatePasses()

const {
  formOpen,
  returnOpen,
  slipOpen,
  cancelOpen,
  editing,
  returningPass,
  slipPass,
  cancellingPass,
  formError,
  returnError,
  openCreate,
  openEdit,
  openReturn,
  openSlip,
  openCancel,
  handleCreate,
  handleUpdate,
  handleMarkReturned,
  handleConfirmCancel,
} = useGatePassDialogs({
  create: (payload) => createMutation.mutateAsync(payload),
  update: (payload) => updateMutation.mutateAsync(payload),
})

const activeSemesterId = computed(() =>
  semesterId.value !== 'ALL' ? semesterId.value : undefined,
)

function resetFilters() {
  direction.value = 'ALL'
  status.value = 'ALL'
  classroomId.value = 'ALL'
  semesterId.value = 'ALL'
  passDate.value = ''
  studentId.value = ''
}

const columns = computed(() =>
  createGatePassesColumns({
    canManage: canManage.value,
    onMarkReturned: openReturn,
    onPrintSlip: openSlip,
    onEdit: openEdit,
    onCancel: openCancel,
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
        <CardTitle size="lg">Izin Keluar-Masuk</CardTitle>
        <Button
          v-if="canManage"
          type="button"
          data-testid="add-gate-pass-button"
          @click="openCreate"
        >
          <Plus aria-hidden="true" />
          Catat Izin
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
          <AlertTitle>Gagal memuat data izin keluar-masuk</AlertTitle>
          <AlertDescription class="flex items-center justify-between gap-2">
            <span>Terjadi kesalahan saat mengambil daftar izin santri.</span>
            <Button
              type="button"
              variant="outline"
              @click="() => void refetch()"
            >
              Muat Ulang
            </Button>
          </AlertDescription>
        </Alert>

        <GatePassesDataTable
          v-else
          v-model:page="page"
          v-model:page-size="pageSize"
          v-model:sort="sort"
          v-model:search="search"
          v-model:direction="direction"
          v-model:status="status"
          v-model:classroom-id="classroomId"
          v-model:semester-id="semesterId"
          v-model:pass-date="passDate"
          :columns="columns"
          :gate-passes="gatePasses"
          :total-items="totalItems"
          :classrooms="classrooms"
          :semesters="semesters"
          :is-loading="isPending"
          @reset-filters="resetFilters"
        />
      </CardContent>
      <CardFooter plain />
    </Card>

    <GatePassesDialogs
      v-model:form-open="formOpen"
      v-model:return-open="returnOpen"
      v-model:slip-open="slipOpen"
      v-model:cancel-open="cancelOpen"
      :can-manage="canManage"
      :editing="editing"
      :returning-pass="returningPass"
      :slip-pass="slipPass"
      :cancelling-pass="cancellingPass"
      :school-profile="schoolProfile"
      :default-student-id="studentId || undefined"
      :default-semester-id="activeSemesterId"
      :submitting="
        createMutation.isPending.value || updateMutation.isPending.value
      "
      :cancelling="updateMutation.isPending.value"
      :form-error="formError"
      :return-error="returnError"
      @create="handleCreate"
      @update="handleUpdate"
      @mark-returned="handleMarkReturned"
      @confirm-cancel="handleConfirmCancel"
    />
  </div>
</template>
