<script setup lang="ts">
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import type { ExamCategory } from '@/features/exam-shared/examType'
import { useActivityForm } from '../composables/useActivityForm'
import type {
  ActivityCreatePayload,
  ClassroomOption,
  EventOption,
  GradeOption,
  PackageOption,
  SubjectOption,
} from '../types'
import ActivityScheduleFields from './ActivityScheduleFields.vue'
import ActivityTargetFields from './ActivityTargetFields.vue'
import ActivityTypeDeliveryFields from './ActivityTypeDeliveryFields.vue'

const props = defineProps<{
  semesterId: string
  grades: GradeOption[]
  classrooms: ClassroomOption[]
  packages: PackageOption[]
  subjects?: SubjectOption[]
  events?: EventOption[]
  category?: ExamCategory
  fixedEventId?: string
  isAdmin: boolean
  canManageEvents?: boolean
  submitting?: boolean
}>()

const emit = defineEmits<{
  submit: [payload: ActivityCreatePayload]
}>()

const {
  values,
  setFieldValue,
  availableTypes,
  noTypeAvailable,
  isExamType,
  isOffline,
  fixedEvent,
  presetTimings,
  visibleClassrooms,
  periodOptions,
  packageOptions,
  subjectOptions,
  onSubmit,
} = useActivityForm(props, (payload) => emit('submit', payload))
</script>

<template>
  <form
    id="activity-form"
    class="grid gap-4 sm:grid-cols-2"
    @submit.prevent="onSubmit"
  >
    <Alert
      v-if="noTypeAvailable"
      variant="destructive"
      class="sm:col-span-2"
    >
      <AlertDescription>
        Belum ada periode ASTS yang aktif. Minta tata usaha atau kurikulum
        membuka periode ASTS sebelum membuat kegiatan ujian.
      </AlertDescription>
    </Alert>

    <ActivityTypeDeliveryFields
      :is-exam-type="isExamType"
      :is-offline="isOffline"
      :fixed-event-locked="fixedEvent !== null"
      :available-types="availableTypes"
      :period-options="periodOptions"
    />

    <ActivityTargetFields
      :grade-id="values.gradeId"
      :grades="grades"
      :classrooms="classrooms"
      :visible-classrooms="visibleClassrooms"
      :subject-options="subjectOptions"
      :package-options="packageOptions"
      :is-offline="isOffline"
    />

    <ActivityScheduleFields
      :is-offline="isOffline"
      :is-exam-type="isExamType"
      :auto-status="values.autoStatus"
      :preset-timings="presetTimings"
      @update:auto-status="setFieldValue('autoStatus', $event)"
    />
  </form>
</template>
