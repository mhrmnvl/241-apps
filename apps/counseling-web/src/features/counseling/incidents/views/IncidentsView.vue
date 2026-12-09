<script setup lang="ts">
import { computed } from 'vue'
import { useRouter } from 'vue-router'
import { X } from '@lucide/vue'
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
import { Tabs, TabsList, TabsTrigger } from '@mts241alikhlash/ui/tabs'
import IncidentsDataTable from '../components/IncidentsDataTable.vue'
import IncidentsDialogs from '../components/IncidentsDialogs.vue'
import IncidentsHeaderActions from '../components/IncidentsHeaderActions.vue'
import { createIncidentColumns } from '../components/incidentsColumns'
import { useIncidentDialogs } from '../composables/useIncidentDialogs'
import { useIncidents } from '../composables/useIncidents'
import type { Incident } from '../types'

const router = useRouter()
const { hasPermission } = useAuthSession()
const canCreate = computed(() => hasPermission('counseling-incidents.create'))
const canUpdate = computed(() => hasPermission('counseling-incidents.update'))
const canDelete = computed(() => hasPermission('counseling-incidents.delete'))

const {
  kind,
  page,
  pageSize,
  search,
  classroomId,
  semesterId,
  studentId,
  severity,
  status,
  sort,
  incidents,
  totalItems,
  isPending,
  isError,
  refetch,
  classrooms,
  semesters,
  schoolProfile,
  ethicsRules,
  createMutation,
  updateMutation,
  deleteMutation,
} = useIncidents()

const {
  violationOpen,
  tardinessOpen,
  slipOpen,
  isViolationEdit,
  loadingEdit,
  editLoadError,
  editingViolation,
  editingTardiness,
  slipIncident,
  formError,
  openCreateViolation,
  openCreateTardiness,
  openEdit,
  openSlip,
  handleCreate,
  handleUpdate,
} = useIncidentDialogs({
  create: (payload) => createMutation.mutateAsync(payload),
  update: (payload) => updateMutation.mutateAsync(payload),
})

const activeSemesterId = computed(() =>
  semesterId.value !== 'ALL' ? semesterId.value : undefined,
)

function onKindChange(val: string | number) {
  if (val === 'VIOLATION' || val === 'TARDINESS') {
    kind.value = val
  }
}

function openDetail(row: Incident) {
  void router.push(`/incidents/${row.id}`)
}

function resetFilters() {
  classroomId.value = 'ALL'
  semesterId.value = 'ALL'
  severity.value = 'ALL'
  status.value = 'ALL'
  studentId.value = ''
}

const columns = computed(() =>
  createIncidentColumns({
    kind: kind.value,
    canUpdate: canUpdate.value,
    canDelete: canDelete.value,
    onView: openDetail,
    onEdit: (row) => void openEdit(row),
    onDelete: (row) => deleteMutation.mutateAsync(row.id),
    onPrintSlip: openSlip,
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
        <CardTitle size="lg">Pelanggaran &amp; Kesiangan</CardTitle>
        <IncidentsHeaderActions
          :can-create="canCreate"
          @create-tardiness="openCreateTardiness"
          @create-violation="openCreateViolation"
        />
      </CardHeader>

      <CardContent
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto px-4 pt-2 pb-4"
      >
        <div class="flex flex-wrap items-center justify-between gap-3">
          <Tabs
            :model-value="kind"
            @update:model-value="onKindChange"
          >
            <TabsList>
              <TabsTrigger value="VIOLATION">Pelanggaran</TabsTrigger>
              <TabsTrigger value="TARDINESS">Rekap Kesiangan</TabsTrigger>
            </TabsList>
          </Tabs>

          <Badge
            v-if="studentId"
            variant="secondary"
            class="gap-2"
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
        </div>

        <Alert
          v-if="isError"
          variant="destructive"
          role="alert"
        >
          <AlertTitle>Gagal memuat data pelanggaran &amp; kesiangan</AlertTitle>
          <AlertDescription class="flex items-center justify-between gap-2">
            <span>Terjadi kesalahan saat mengambil daftar insiden.</span>
            <Button
              type="button"
              variant="outline"
              @click="() => void refetch()"
            >
              Muat Ulang
            </Button>
          </AlertDescription>
        </Alert>

        <IncidentsDataTable
          v-else
          v-model:page="page"
          v-model:page-size="pageSize"
          v-model:sort="sort"
          v-model:search="search"
          v-model:classroom-id="classroomId"
          v-model:semester-id="semesterId"
          v-model:severity="severity"
          v-model:status="status"
          :kind="kind"
          :columns="columns"
          :incidents="incidents"
          :total-items="totalItems"
          :classrooms="classrooms"
          :semesters="semesters"
          :is-loading="isPending"
          @row-click="openDetail"
          @reset-filters="resetFilters"
        />
      </CardContent>
      <CardFooter plain />
    </Card>

    <IncidentsDialogs
      v-model:violation-open="violationOpen"
      v-model:tardiness-open="tardinessOpen"
      v-model:slip-open="slipOpen"
      :can-write="canCreate || canUpdate"
      :is-violation-edit="isViolationEdit"
      :loading-edit="loadingEdit"
      :edit-load-error="editLoadError"
      :editing-violation="editingViolation"
      :editing-tardiness="editingTardiness"
      :slip-incident="slipIncident"
      :ethics-rules="ethicsRules"
      :school-profile="schoolProfile"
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
