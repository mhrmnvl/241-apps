<script setup lang="ts">
import { computed } from 'vue'
import {
  AlertDialog,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from '@mts241alikhlash/ui/alert-dialog'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Dialog,
  DialogBody,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@mts241alikhlash/ui/dialog'
import type { NamedOption } from '@/features/exam-bank/types'
import ScheduleFormDialog from '@/features/exam-schedule/components/ScheduleFormDialog.vue'
import type { ExamType } from '@/features/exam-shared/examType'
import { useExamPackageStore } from '../stores/examPackageStore'
import type { ExamPackageSummary } from '../types'
import PackageCreateDialog from './PackageCreateDialog.vue'
import PackageFilterFields from './PackageFilterFields.vue'
import PackageHistoryDialog from './PackageHistoryDialog.vue'
import RenamePackageDialog from './RenamePackageDialog.vue'

const props = defineProps<{
  filterOpen: boolean
  hideSubject?: boolean
  defaultSubjectId?: string
  subjectId: string
  gradeId: string
  status: string
  subjects: NamedOption[]
  grades: NamedOption[]
  activeFiltersCount: number
  createOpen: boolean
  historyTarget: ExamPackageSummary | null
  submitTarget: ExamPackageSummary | null
  submitting: boolean
  submitError: string | null
  renameTarget: ExamPackageSummary | null
  scheduleTarget: ExamPackageSummary | null
}>()

const emit = defineEmits<{
  'update:filterOpen': [value: boolean]
  'update:subjectId': [value: string]
  'update:gradeId': [value: string]
  'update:status': [value: string]
  'update:createOpen': [value: boolean]
  'update:historyTarget': [value: ExamPackageSummary | null]
  'update:submitTarget': [value: ExamPackageSummary | null]
  'update:renameTarget': [value: ExamPackageSummary | null]
  'update:scheduleTarget': [value: ExamPackageSummary | null]
  resetFilters: []
  created: [id: string]
  confirmSubmit: []
  renamed: []
  scheduled: [type: ExamType]
}>()

const store = useExamPackageStore()
const historySubjectName = computed(() =>
  props.historyTarget ? store.subjectName(props.historyTarget.subjectId) : '-',
)
const historyGradeName = computed(() =>
  props.historyTarget ? store.gradeName(props.historyTarget.gradeId) : '-',
)
</script>

<template>
  <Dialog
    :open="filterOpen"
    @update:open="emit('update:filterOpen', $event)"
  >
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>Filter Paket</DialogTitle>
        <DialogDescription>
          Pilih mapel, tingkat, dan status paket.
        </DialogDescription>
      </DialogHeader>
      <DialogBody class="space-y-4">
        <PackageFilterFields
          full-width
          :hide-subject="hideSubject"
          :subject-id="subjectId"
          :grade-id="gradeId"
          :status="status"
          :subjects="subjects"
          :grades="grades"
          @update:subject-id="emit('update:subjectId', $event)"
          @update:grade-id="emit('update:gradeId', $event)"
          @update:status="emit('update:status', $event)"
        />
      </DialogBody>
      <DialogFooter standard>
        <Button
          type="button"
          variant="outline"
          :disabled="activeFiltersCount === 0"
          @click="emit('resetFilters')"
        >
          Atur Ulang
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>

  <PackageCreateDialog
    v-if="createOpen"
    :open="createOpen"
    :default-subject-id="defaultSubjectId"
    @update:open="emit('update:createOpen', $event)"
    @created="emit('created', $event)"
  />

  <AlertDialog
    :open="submitTarget !== null"
    @update:open="
      (value: boolean) => !value && emit('update:submitTarget', null)
    "
  >
    <AlertDialogContent>
      <AlertDialogHeader>
        <AlertDialogTitle>Ajukan paket?</AlertDialogTitle>
        <AlertDialogDescription>
          {{ submitTarget?.title }} akan dikirim ke penyetuju. Selama menunggu
          tinjauan, paket tidak bisa diubah.
        </AlertDialogDescription>
      </AlertDialogHeader>
      <p
        v-if="submitError"
        class="text-control text-destructive"
        role="alert"
      >
        {{ submitError }}
      </p>
      <AlertDialogFooter>
        <AlertDialogCancel>Batal</AlertDialogCancel>
        <Button
          type="button"
          :disabled="submitting"
          @click="emit('confirmSubmit')"
        >
          {{ submitting ? 'Mengajukan…' : 'Ajukan' }}
        </Button>
      </AlertDialogFooter>
    </AlertDialogContent>
  </AlertDialog>

  <PackageHistoryDialog
    v-if="historyTarget"
    :open="true"
    :pkg="historyTarget"
    :subject-name="historySubjectName"
    :grade-name="historyGradeName"
    @update:open="
      (value: boolean) => !value && emit('update:historyTarget', null)
    "
  />

  <RenamePackageDialog
    v-if="renameTarget"
    :open="true"
    :package-id="renameTarget.id"
    :title="renameTarget.title"
    @update:open="
      (value: boolean) => !value && emit('update:renameTarget', null)
    "
    @renamed="emit('renamed')"
  />

  <ScheduleFormDialog
    v-if="scheduleTarget"
    :open="true"
    :package-id="scheduleTarget.id"
    :package-grade-id="scheduleTarget.gradeId"
    :package-title="scheduleTarget.title"
    @update:open="
      (value: boolean) => !value && emit('update:scheduleTarget', null)
    "
    @saved="emit('scheduled', $event)"
  />
</template>
