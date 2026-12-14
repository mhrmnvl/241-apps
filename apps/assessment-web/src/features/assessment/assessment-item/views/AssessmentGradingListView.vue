<script setup lang="ts">
import { computed, ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { Filter } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { DataTable, DataTableEmpty, SearchInput } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import {
  EVERY_CLASSROOM,
  EVERY_GRADE,
  EVERY_SUBJECT,
} from '@/features/lookup/teaching-assignment'
import AssessmentItemFilterDialog from '../components/AssessmentItemFilterDialog.vue'
import AssessmentItemFilters from '../components/AssessmentItemFilters.vue'
import { createAssessmentItemColumns } from '../components/itemColumns'
import { useAssessmentItemScope } from '../composables/useAssessmentItemScope'
import { categoryFromRoute } from '../constants/category'
import type { AssessmentItem } from '../types'

const route = useRoute()
const router = useRouter()
const { can } = useRoleGuard()

const category = computed(() => categoryFromRoute(route.meta))
const isExam = computed(() => category.value === 'EXAM')
const pageTitle = computed(() =>
  isExam.value ? 'Penilaian Ujian' : 'Butir Penilaian',
)
const itemNoun = computed(() => (isExam.value ? 'ujian' : 'tugas'))

const scope = useAssessmentItemScope(category)
const filterOpen = ref(false)
const canGrade = computed(
  () =>
    can('student-scores.manage') || can('student-scores.manage-assigned'),
)

const semesterModel = computed({
  get: () => scope.selectedSemesterId.value ?? '',
  set: (v: string) => {
    scope.selectedSemesterId.value = v || null
  },
})
const gradeModel = computed({
  get: () =>
    scope.selectedGradeId.value === EVERY_GRADE
      ? ''
      : scope.selectedGradeId.value,
  set: (v: string) => {
    scope.selectedGradeId.value = v || EVERY_GRADE
  },
})
const classroomModel = computed({
  get: () =>
    scope.taskClassroomId.value === EVERY_CLASSROOM
      ? ''
      : scope.taskClassroomId.value,
  set: (v: string) => {
    scope.taskClassroomId.value = v || EVERY_CLASSROOM
  },
})
const subjectModel = computed({
  get: () =>
    scope.taskSubjectId.value === EVERY_SUBJECT
      ? ''
      : scope.taskSubjectId.value,
  set: (v: string) => {
    scope.taskSubjectId.value = v || EVERY_SUBJECT
  },
})

function openGrading(item: AssessmentItem) {
  void router.push({
    name: 'student-score-grading',
    params: { assessmentItemId: item.id },
    query: {
      ...(isExam.value ? { category: 'exam' } : {}),
      grade: scope.selectedGradeId.value,
      classroom: scope.taskClassroomId.value,
      subject: scope.taskSubjectId.value,
    },
  })
}

const emptyMessage = computed(() => {
  if (scope.waitingFor.value) return scope.waitingFor.value
  if (scope.search.value.trim()) {
    return `Tidak ada ${itemNoun.value} yang cocok dengan pencarian.`
  }
  return isExam.value
    ? 'Belum ada butir ujian untuk dinilai.'
    : 'Belum ada tugas untuk dinilai.'
})

const columns = computed(() =>
  createAssessmentItemColumns({
    canUpdate: false,
    canDelete: false,
    typeFirst: true,
    nameLabel: isExam.value ? 'Nama Ujian' : 'Nama Tugas',
    showDate: true,
    showStatus: true,
    onGrade: canGrade.value ? openGrading : undefined,
  }).filter((column) => canGrade.value || column.id !== 'actions'),
)
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">{{ pageTitle }}</CardTitle>
      </CardHeader>

      <CardContent
        variant="standard"
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto"
      >
        <DataTable
          mobile="cards"
          :columns="columns"
          :data="scope.filteredItems.value"
          :page="scope.page.value"
          :page-size="scope.pageSize.value"
          :hide-pagination="scope.filteredItems.value.length <= 25"
          :is-loading="scope.relatedLoading.value || scope.itemsLoading.value"
          :item-label="itemNoun"
          :row-clickable="() => canGrade"
          @row-click="(row) => canGrade && openGrading(row)"
          @update:page="scope.page.value = $event"
          @update:page-size="
            (size) => {
              scope.pageSize.value = size
              scope.page.value = 1
            }
          "
        >
          <template #filters>
            <AssessmentItemFilters
              v-model:semester-id="semesterModel"
              v-model:grade-id="gradeModel"
              v-model:classroom-id="classroomModel"
              v-model:subject-id="subjectModel"
              :semesters="scope.semesters.value"
              :grade-options="scope.gradeFilterOptions.value"
              :classroom-options="scope.classroomFilterOptions.value"
              :subject-options="scope.subjectFilterOptions.value"
              :has-grade-choice="scope.hasGradeChoice.value"
              :has-classroom-choice="scope.hasClassroomChoice.value"
              :has-subject-choice="scope.hasSubjectChoice.value"
              :grade-selected="scope.selectedGradeId.value !== EVERY_GRADE"
              :classroom-selected="
                scope.taskClassroomId.value !== EVERY_CLASSROOM
              "
            />
          </template>
          <template #header-right>
            <SearchInput
              v-model="scope.search.value"
              class="sm:w-48"
              :label="`Cari nama ${itemNoun}`"
            />
          </template>
          <template #mobile-toolbar>
            <SearchInput
              v-model="scope.search.value"
              :label="`Cari nama ${itemNoun}`"
              class="w-full"
            />
          </template>
          <template #mobile-filter>
            <Button
              variant="outline"
              class="relative shrink-0"
              @click="filterOpen = true"
            >
              <Filter class="size-4" />
              Filter
              <span
                v-if="scope.activeFiltersCount.value"
                class="absolute -top-1.5 -right-1.5 flex size-5 items-center justify-center rounded-full bg-primary text-xs text-primary-foreground"
              >
                {{ scope.activeFiltersCount.value }}
              </span>
            </Button>
          </template>
          <template #empty>
            <DataTableEmpty :message="emptyMessage" />
          </template>
        </DataTable>
      </CardContent>
      <CardFooter plain />
    </Card>

    <AssessmentItemFilterDialog
      v-model:open="filterOpen"
      v-model:semester-id="semesterModel"
      v-model:grade-id="gradeModel"
      v-model:classroom-id="classroomModel"
      v-model:subject-id="subjectModel"
      :title="pageTitle"
      :semesters="scope.semesters.value"
      :grade-options="scope.gradeFilterOptions.value"
      :classroom-options="scope.classroomFilterOptions.value"
      :subject-options="scope.subjectFilterOptions.value"
      :has-grade-choice="scope.hasGradeChoice.value"
      :has-classroom-choice="scope.hasClassroomChoice.value"
      :has-subject-choice="scope.hasSubjectChoice.value"
      :grade-selected="scope.selectedGradeId.value !== EVERY_GRADE"
      :classroom-selected="scope.taskClassroomId.value !== EVERY_CLASSROOM"
      :active-filters-count="scope.activeFiltersCount.value"
      @reset="scope.resetFilters"
    />
  </div>
</template>
