<script setup lang="ts">
import { computed, ref } from 'vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import {
  BackButton,
  DataTable,
  DataTableEmpty,
  SearchInput,
} from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import {
  Dialog,
  DialogBody,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@mts241alikhlash/ui/dialog'
import { AcademicPeriodFilter } from '@/features/lookup/semester'
import AssessmentWeightDialog from '../components/AssessmentWeightDialog.vue'
import {
  createClassroomWeightColumns,
  createGradeWeightColumns,
  createSubjectWeightColumns,
  type AssessmentWeightRow,
} from '../components/weightColumns'
import { useAssessmentWeightDrill } from '../composables/useAssessmentWeightDrill'

const { can } = useRoleGuard()
const canUpdate = computed(() => can('assessment-items.update'))
const drill = useAssessmentWeightDrill()

const filterOpen = ref(false)
const dialogOpen = ref(false)
const dialogAssignment = ref<AssessmentWeightRow | null>(null)

const semesterModel = computed({
  get: () => drill.selectedSemesterId.value ?? '',
  set: (value: string) => {
    drill.selectedSemesterId.value = value || null
  },
})

const pageTitle = computed(() => {
  if (drill.level.value === 'classroom') return `Tingkat ${drill.gradeName.value}`
  if (drill.level.value === 'grade') return drill.subjectName.value
  return 'Bobot Penilaian'
})

const backLabel = computed(() =>
  drill.level.value === 'classroom'
    ? 'Kembali ke daftar tingkat'
    : 'Kembali ke daftar mapel',
)

const subjectColumns = computed(() =>
  createSubjectWeightColumns((row) => drill.openSubject(row)),
)
const gradeColumns = computed(() =>
  createGradeWeightColumns((row) => drill.openGrade(row)),
)
const classroomColumns = computed(() =>
  createClassroomWeightColumns({
    canUpdate: canUpdate.value,
    onEdit: (row) => {
      dialogAssignment.value = row
      dialogOpen.value = true
    },
  }),
)

function openEdit(row: AssessmentWeightRow) {
  if (!canUpdate.value) return
  dialogAssignment.value = row
  dialogOpen.value = true
}
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <div class="flex min-w-0 items-center gap-3">
          <BackButton
            v-if="drill.level.value !== 'subject'"
            :label="backLabel"
            @click="drill.goBack"
          />
          <CardTitle size="lg">{{ pageTitle }}</CardTitle>
        </div>
      </CardHeader>

      <CardContent
        variant="standard"
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto"
      >
        <DataTable
          v-if="drill.level.value === 'subject'"
          mobile="cards"
          :columns="subjectColumns"
          :data="drill.subjectRows.value"
          :page="drill.page.value"
          :page-size="drill.pageSize.value"
          :is-loading="drill.relatedLoading.value"
          item-label="mata pelajaran"
          :row-clickable="() => true"
          @row-click="drill.openSubject"
          @update:page="drill.page.value = $event"
          @update:page-size="
            (size) => {
              drill.pageSize.value = size
              drill.page.value = 1
            }
          "
        >
          <template #filters>
            <AcademicPeriodFilter
              v-model:semester-id="semesterModel"
              :semesters="drill.semesters.value"
            />
          </template>
          <template #header-right>
            <SearchInput
              v-model="drill.search.value"
              class="sm:w-48"
              label="Cari mata pelajaran"
            />
          </template>
          <template #mobile-toolbar>
            <SearchInput
              v-model="drill.search.value"
              label="Cari mata pelajaran"
              class="w-full"
            />
          </template>
          <template #mobile-filter>
            <Button
              variant="outline"
              class="shrink-0"
              @click="filterOpen = true"
            >
              Filter
            </Button>
          </template>
          <template #empty>
            <DataTableEmpty message="Tidak ada mata pelajaran pada semester ini." />
          </template>
        </DataTable>

        <DataTable
          v-else-if="drill.level.value === 'grade'"
          mobile="cards"
          :columns="gradeColumns"
          :data="drill.gradeRows.value"
          :is-loading="drill.relatedLoading.value"
          item-label="tingkat"
          hide-per-page
          hide-pagination
          :row-clickable="() => true"
          @row-click="drill.openGrade"
        >
          <template #empty>
            <DataTableEmpty message="Tidak ada tingkat untuk mata pelajaran ini." />
          </template>
        </DataTable>

        <DataTable
          v-else
          mobile="cards"
          :columns="classroomColumns"
          :data="drill.classroomRows.value"
          :is-loading="drill.weightsLoading.value"
          item-label="kelas"
          hide-per-page
          hide-pagination
          :row-clickable="() => canUpdate"
          @row-click="openEdit"
        >
          <template #empty>
            <DataTableEmpty message="Tidak ada kelas untuk tingkat ini." />
          </template>
        </DataTable>
      </CardContent>
      <CardFooter plain />
    </Card>

    <Dialog
      v-if="drill.level.value === 'subject'"
      v-model:open="filterOpen"
    >
      <DialogContent size="md">
        <DialogHeader standard>
          <DialogTitle>Filter Bobot Penilaian</DialogTitle>
          <DialogDescription>
            Pilih tahun ajaran dan semester untuk menampilkan bobot penilaian.
          </DialogDescription>
        </DialogHeader>
        <DialogBody class="space-y-4">
          <AcademicPeriodFilter
            v-model:semester-id="semesterModel"
            :semesters="drill.semesters.value"
            full-width
          />
        </DialogBody>
        <DialogFooter standard>
          <Button @click="filterOpen = false">Tutup</Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>

    <AssessmentWeightDialog
      v-model:open="dialogOpen"
      :teaching-assignment-id="dialogAssignment?.id ?? null"
      :subject-name="dialogAssignment?.subjectName"
      :classroom-code="dialogAssignment?.classroomCode"
      @saved="drill.refreshAssignment"
    />
  </div>
</template>
