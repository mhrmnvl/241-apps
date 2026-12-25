<script setup lang="ts">
import { FormDialog } from '@mts241alikhlash/ui'
import { todayWib } from '@mts241alikhlash/web-shared/utils/format'
import { computed, watch } from 'vue'
import { useForm } from '@mts241alikhlash/ui/form'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import type {
  EmployeeRef,
  SemesterRef,
} from '@/features/counseling/references/types'
import {
  activityFormSchema,
  toCreateActivityInput,
  toUpdateActivityInput,
} from '../schemas/activitySchema'
import type {
  ActivityCategory,
  ActivityDetail,
  ActivityStatus,
  CreateActivityInput,
  UpdateActivityInput,
} from '../types'
import ActivityFormFields from './ActivityFormFields.vue'

const props = defineProps<{
  open: boolean
  editing: ActivityDetail | null
  isEditMode?: boolean
  loading?: boolean
  loadError?: string | null
  semesters: readonly SemesterRef[]
  employees: readonly EmployeeRef[]
  defaultSemesterId?: string
  submitting?: boolean
  errorMessage?: string | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  create: [payload: CreateActivityInput]
  update: [payload: { id: string; data: UpdateActivityInput }]
}>()

const dialogEditMode = computed(() =>
  Boolean(props.editing ?? props.isEditMode),
)

const { handleSubmit, resetForm, values, setFieldValue } = useForm({
  validationSchema: activityFormSchema,
  initialValues: {
    title: '',
    category: 'LDKS' as ActivityCategory,
    semesterId: '',
    academicYearLabel: '',
    startDate: todayWib(),
    endDate: todayWib(),
    location: '',
    picUserId: '',
    participantCount: '',
    status: 'PLANNED' as ActivityStatus,
    summary: '',
  },
})

function defaultAcademicYear(semesterId: string): string {
  if (!semesterId) return ''
  return (
    props.semesters.find((s) => s.id === semesterId)?.academicYearName ?? ''
  )
}

watch(
  () => [props.open, props.editing, props.defaultSemesterId] as const,
  ([isOpen, editing, defaultSemesterId]) => {
    if (!isOpen) return
    const nextSemester = editing?.semesterId ?? defaultSemesterId ?? ''
    resetForm({
      values: {
        title: editing?.title ?? '',
        category: editing?.category ?? 'LDKS',
        semesterId: nextSemester,
        academicYearLabel:
          editing?.academicYearLabel ?? defaultAcademicYear(nextSemester),
        startDate: editing?.startDate ?? todayWib(),
        endDate: editing?.endDate ?? todayWib(),
        location: editing?.location ?? '',
        picUserId: editing?.picUserId ?? '',
        participantCount:
          editing?.participantCount !== null &&
          editing?.participantCount !== undefined
            ? String(editing.participantCount)
            : '',
        status: editing?.status ?? 'PLANNED',
        summary: editing?.summary ?? '',
      },
    })
  },
  { immediate: true },
)

function onSemesterSelected(semesterId: string) {
  if (!semesterId || values.academicYearLabel.trim()) return
  const label = defaultAcademicYear(semesterId)
  if (label) {
    setFieldValue('academicYearLabel', label)
  }
}

const onSubmit = handleSubmit((form) => {
  if (props.editing) {
    emit('update', {
      id: props.editing.id,
      data: toUpdateActivityInput(form),
    })
    return
  }
  if (dialogEditMode.value) return
  emit('create', toCreateActivityInput(form))
})
</script>

<template>
  <FormDialog
    :open="open"
    :title="dialogEditMode ? 'Ubah Data Kegiatan' : 'Tambah Arsip Kegiatan'"
    description="Catat agenda kegiatan kesantrian beserta jadwal, penanggung jawab, dan ringkasan arsip."
    submit-label="Simpan"
    submitting-label="Menyimpan..."
    :submitting="submitting"
    :submit-disabled="loading || Boolean(loadError)"
    size="xl"
    :error-message="loadError || errorMessage"
    @update:open="emit('update:open', $event)"
    @submit="onSubmit"
  >
    <div
      v-if="loading"
      class="space-y-3"
    >
      <Skeleton class="h-10 w-full" />
      <Skeleton class="h-10 w-full" />
      <Skeleton class="h-24 w-full" />
    </div>

    <ActivityFormFields
      v-else-if="!loadError"
      :semesters="semesters"
      :employees="employees"
      :disabled="submitting"
      @semester-selected="onSemesterSelected"
    />
  </FormDialog>
</template>
