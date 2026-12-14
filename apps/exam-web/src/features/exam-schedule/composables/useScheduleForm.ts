import { computed, onMounted, ref, watch } from 'vue'
import { toast } from 'vue-sonner'
import { useForm } from '@mts241alikhlash/ui/form'
import type { ExamEvent } from '@/features/exam-event/types'
import type { ExamPackageSummary } from '@/features/exam-package/types'
import {
  EXAM_TYPES,
  categoryOf,
  type ExamCategory,
  type ExamType,
} from '@/features/exam-shared/examType'
import type { Classroom } from '@/features/lookup/classroom'
import { buildScheduleFormSchema } from '../schemas/scheduleFormSchema'
import { examScheduleService } from '../services/examScheduleService'
import type { ExamSchedule } from '../types'
import { fromInstant, toInstant } from '../utils/instant'

export interface ScheduleFormProps {
  open: boolean
  schedule?: ExamSchedule | null
  category?: ExamCategory
  eventId?: string
  date?: string
  packageId?: string
  packageGradeId?: string
  packageTitle?: string
}

export interface ScheduleFormEmit {
  (event: 'update:open', value: boolean): void
  (event: 'saved', type: ExamType): void
}

export function useScheduleForm(
  props: ScheduleFormProps,
  emit: ScheduleFormEmit,
) {
  const existing = computed(() => props.schedule ?? null)
  const isEdit = computed(() => existing.value !== null)

  const allowedTypes = computed(() =>
    props.category
      ? EXAM_TYPES.filter((item) => categoryOf(item) === props.category)
      : EXAM_TYPES,
  )

  const typeLocked =
    props.schedule != null &&
    (props.schedule.hasSessions || props.schedule.kind === 'MAKEUP')

  const start = existing.value ? fromInstant(existing.value.startsAt) : null
  const end = existing.value ? fromInstant(existing.value.endsAt) : null

  const { handleSubmit, isSubmitting, values, setFieldValue, resetForm } =
    useForm({
      validationSchema: buildScheduleFormSchema(isEdit),
      initialValues: {
        eventId: existing.value?.eventId ?? props.eventId ?? '',
        type: existing.value?.type ?? allowedTypes.value[0] ?? '',
        packageId: '',
        classroomId: '',
        startDate: start?.date ?? props.date ?? '',
        startTime: start?.time ?? '',
        endDate: end?.date ?? props.date ?? '',
        endTime: end?.time ?? '',
        durationMinutes: existing.value?.durationMinutes ?? 90,
      },
    })

  const packages = ref<ExamPackageSummary[]>([])
  const classrooms = ref<Classroom[]>([])
  const events = ref<ExamEvent[]>([])
  const classroomsLoaded = ref(false)
  const saveError = ref<string | null>(null)
  let classroomRequest = 0

  const isExamType = computed(
    () => values.type !== '' && categoryOf(values.type as ExamType) === 'EXAM',
  )

  const periodOptions = computed(() =>
    events.value
      .filter((item) => item.type === values.type)
      .map((item) => ({ value: item.id, label: item.name })),
  )

  const packageOptions = computed(() =>
    packages.value.map((item) => ({ value: item.id, label: item.title })),
  )

  const packageName = computed(
    () =>
      packages.value.find((item) => item.id === values.packageId)?.title ??
      props.packageTitle ??
      '',
  )

  function gradeOf(id: string): string | undefined {
    if (id === props.packageId && props.packageGradeId) {
      return props.packageGradeId
    }
    return packages.value.find((item) => item.id === id)?.gradeId
  }

  watch(
    () => values.type,
    (next) => {
      if (props.eventId && !isEdit.value) return
      if (next && categoryOf(next as ExamType) === 'EXAM') {
        const matching = events.value.filter((item) => item.type === next)
        if (!matching.some((item) => item.id === values.eventId)) {
          setFieldValue('eventId', matching[0]?.id ?? '')
        }
      } else if (!isEdit.value) {
        setFieldValue('eventId', '')
      }
    },
  )

  watch(
    () => values.packageId,
    async (id) => {
      const request = ++classroomRequest
      setFieldValue('classroomId', '')
      classrooms.value = []
      classroomsLoaded.value = false
      const gradeId = gradeOf(id ?? '')
      if (!gradeId) return
      const loaded = await examScheduleService.loadClassrooms(gradeId)
      if (request !== classroomRequest) return
      classrooms.value = loaded
      classroomsLoaded.value = true
    },
  )

  onMounted(async () => {
    events.value = await examScheduleService.loadEvents()
    const fixed = events.value.find((item) => item.id === props.eventId)
    if (fixed && !isEdit.value) setFieldValue('type', fixed.type)
    if (isExamType.value && values.eventId === '') {
      setFieldValue(
        'eventId',
        events.value.find((item) => item.type === values.type)?.id ?? '',
      )
    }
    if (isEdit.value) return
    if (props.packageId && props.packageGradeId) {
      setFieldValue('packageId', props.packageId)
      return
    }
    packages.value = await examScheduleService.loadPackages()
    if (props.packageId) setFieldValue('packageId', props.packageId)
  })

  const onSubmit = handleSubmit(async (form) => {
    saveError.value = null
    const windowPayload = {
      type: (typeLocked && existing.value
        ? existing.value.type
        : form.type) as ExamType,
      startsAt: toInstant(form.startDate, form.startTime),
      endsAt: toInstant(form.endDate, form.endTime),
      durationMinutes: form.durationMinutes,
      ...(form.eventId || isEdit.value
        ? { eventId: form.eventId || null }
        : {}),
    }
    const result = existing.value
      ? await examScheduleService.saveSchedule(
          { mode: 'edit', id: existing.value.id },
          windowPayload,
        )
      : await examScheduleService.saveSchedule(
          { mode: 'create' },
          {
            packageId: form.packageId,
            classroomId: form.classroomId,
            ...windowPayload,
          },
        )
    if (!result.success) {
      saveError.value = result.error
      return
    }
    toast.success(
      existing.value ? 'Perubahan jadwal disimpan.' : 'Jadwal ditambahkan.',
    )
    emit('saved', form.type as ExamType)
    emit('update:open', false)
  })

  function close() {
    resetForm()
    saveError.value = null
    emit('update:open', false)
  }

  return {
    isEdit,
    allowedTypes,
    typeLocked,
    isSubmitting,
    values,
    classrooms,
    classroomsLoaded,
    saveError,
    isExamType,
    periodOptions,
    packageOptions,
    packageName,
    onSubmit,
    close,
  }
}
