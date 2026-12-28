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
import ScheduleFormDialog from '@/features/exam-schedule/components/ScheduleFormDialog.vue'
import type { ExamType } from '@/features/exam-shared/examType'
import { useExamPackageStore } from '../stores/examPackageStore'
import type { ExamPackageSummary } from '../types'
import PackageCreateDialog from './PackageCreateDialog.vue'
import PackageHistoryDialog from './PackageHistoryDialog.vue'
import RenamePackageDialog from './RenamePackageDialog.vue'

const props = defineProps<{
  defaultSubjectId?: string
  createOpen: boolean
  historyTarget: ExamPackageSummary | null
  submitTarget: ExamPackageSummary | null
  submitting: boolean
  submitError: string | null
  renameTarget: ExamPackageSummary | null
  scheduleTarget: ExamPackageSummary | null
}>()

const emit = defineEmits<{
  'update:createOpen': [value: boolean]
  'update:historyTarget': [value: ExamPackageSummary | null]
  'update:submitTarget': [value: ExamPackageSummary | null]
  'update:renameTarget': [value: ExamPackageSummary | null]
  'update:scheduleTarget': [value: ExamPackageSummary | null]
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
