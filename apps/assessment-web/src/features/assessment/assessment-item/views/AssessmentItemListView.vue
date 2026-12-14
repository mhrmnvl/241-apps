<script setup lang="ts">
import { computed, ref } from 'vue'
import { useRoute } from 'vue-router'
import { toast } from 'vue-sonner'
import { Filter, Plus } from '@lucide/vue'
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
import { notifyAssessmentError } from '@/shared/api/errorMessage'
import { assessmentItemApi } from '../api/assessmentItemApi'
import AssessmentItemFilterDialog from '../components/AssessmentItemFilterDialog.vue'
import AssessmentItemFilters from '../components/AssessmentItemFilters.vue'
import AssessmentItemFormDialog from '../components/AssessmentItemFormDialog.vue'
import { createAssessmentItemColumns } from '../components/itemColumns'
import { useAssessmentItemScope } from '../composables/useAssessmentItemScope'
import { CATEGORY_TYPES, categoryFromRoute } from '../constants/category'
import type { AssessmentItem } from '../types'

const route = useRoute()
const { can } = useRoleGuard()
const category = computed(() => categoryFromRoute(route.meta))
const isExam = computed(() => category.value === 'EXAM')
const pageTitle = computed(() =>
  isExam.value ? 'Daftar Ujian' : 'Daftar Tugas',
)
const itemNoun = computed(() => (isExam.value ? 'ujian' : 'tugas'))
const allowedTypes = computed(() =>
  category.value ? CATEGORY_TYPES[category.value] : undefined,
)

const scope = useAssessmentItemScope(category)
const filterOpen = ref(false)
const openForm = ref(false)
const editingItem = ref<AssessmentItem | null>(null)
const canCreate = computed(() => can('assessment-items.create'))
const canUpdate = computed(() => can('assessment-items.update'))
const canDelete = computed(() => can('assessment-items.delete'))

const emptyMessage = computed(() => {
  if (scope.waitingFor.value) return scope.waitingFor.value
  if (scope.search.value.trim()) {
    return `Tidak ada ${itemNoun.value} yang cocok dengan pencarian.`
  }
  return isExam.value ? 'Belum ada butir ujian.' : 'Belum ada tugas.'
})

const columns = computed(() =>
  createAssessmentItemColumns({
    canUpdate: canUpdate.value,
    canDelete: canDelete.value,
    typeFirst: true,
    nameLabel: isExam.value ? 'Nama Ujian' : 'Nama Tugas',
    showDate: true,
    onEdit: (item) => {
      editingItem.value = item
      openForm.value = true
    },
    onDelete: async (item, { closeAlert, setLoading }) => {
      setLoading(true)
      try {
        await assessmentItemApi.delete(item.id)
        toast.success('Tugas berhasil dihapus.')
        closeAlert()
        await scope.refreshItems()
      } catch (err) {
        notifyAssessmentError(err, 'Gagal menghapus tugas.')
      } finally {
        setLoading(false)
      }
    },
  }),
)

function openAddForm() {
  editingItem.value = null
  openForm.value = true
}
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">{{ pageTitle }}</CardTitle>
        <Button
          v-if="!scope.waitingFor.value && canCreate"
          class="shrink-0"
          @click="openAddForm"
        >
          <Plus class="size-4" />
          Tambah
        </Button>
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
              v-model:semester-id="scope.semesterModel.value"
              v-model:grade-id="scope.gradeModel.value"
              v-model:classroom-id="scope.classroomModel.value"
              v-model:subject-id="scope.subjectModel.value"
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
      v-model:semester-id="scope.semesterModel.value"
      v-model:grade-id="scope.gradeModel.value"
      v-model:classroom-id="scope.classroomModel.value"
      v-model:subject-id="scope.subjectModel.value"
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

    <AssessmentItemFormDialog
      v-if="canCreate || canUpdate"
      v-model:open="openForm"
      :assignments="scope.assignments.value"
      :classrooms="scope.classrooms.value"
      :subjects="scope.subjects.value"
      :initial-classroom-id="
        scope.taskClassroomId.value === EVERY_CLASSROOM
          ? null
          : scope.taskClassroomId.value
      "
      :initial-subject-id="
        scope.taskSubjectId.value === EVERY_SUBJECT
          ? null
          : scope.taskSubjectId.value
      "
      :edit-data="editingItem"
      :allowed-types="allowedTypes"
      @save-success="scope.refreshItems"
    />
  </div>
</template>
