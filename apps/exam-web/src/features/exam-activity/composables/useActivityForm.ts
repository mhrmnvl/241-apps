import { computed, onMounted, ref, watch } from 'vue'
import { useForm } from '@mts241alikhlash/ui/form'
import {
  examPresetApi,
  type ExamPolicyPreset,
} from '@/features/exam-preset/api/examPresetApi'
import {
  categoryOf,
  type ExamCategory,
  type ExamType,
} from '@/features/exam-shared/examType'
import { activityFormSchema } from '../schemas/activityFormSchema'
import {
  ACTIVITY_POLICY_DEFAULTS,
  type ActivityCreatePayload,
  type ClassroomOption,
  type EventOption,
  type GradeOption,
  type PackageOption,
  type SubjectOption,
} from '../types'
import {
  buildActivityCreatePayload,
  resolveAvailableTypes,
} from '../utils/activityFormHelpers'

export interface ActivityFormProps {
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
}

export function useActivityForm(
  props: ActivityFormProps,
  emitSubmit: (payload: ActivityCreatePayload) => void,
) {
  const availableTypes = computed(() =>
    resolveAvailableTypes({
      category: props.category,
      isAdmin: props.isAdmin,
      canManageEvents: props.canManageEvents ?? false,
      events: props.events ?? [],
    }),
  )
  const noTypeAvailable = computed(() => availableTypes.value.length === 0)

  const { handleSubmit, values, setFieldValue } = useForm({
    validationSchema: activityFormSchema,
    initialValues: {
      gradeId: '',
      classroomIds: [] as string[],
      packageId: '',
      deliveryMode: 'ONLINE',
      offlineKind: '',
      maxScore: 100,
      autoStatus: true,
      subjectId: '',
      type: availableTypes.value[0] ?? 'DAILY',
      eventId: props.fixedEventId ?? '',
      presetName: availableTypes.value[0] ?? 'DAILY',
      tokenMode: 'ROTATING',
      startDate: '',
      startTime: '',
      endDate: '',
      endTime: '',
      durationMinutes: 90,
    },
  })

  const isExamType = computed(
    () => categoryOf(values.type as ExamType) === 'EXAM',
  )
  const presets = ref<ExamPolicyPreset[] | null>(null)

  onMounted(async () => {
    try {
      presets.value = await examPresetApi.list()
    } catch {
      presets.value = null
    }
  })

  const presetTimings = computed(() => {
    if (presets.value === null) return null
    const chosen = isExamType.value ? values.type : values.presetName
    const policy = presets.value.find((row) => row.type === chosen)?.policy
    return policy === undefined
      ? { ...ACTIVITY_POLICY_DEFAULTS, fallback: true }
      : { ...policy, fallback: false }
  })

  const filteredEvents = computed(() =>
    (props.events ?? []).filter((event) => event.type === values.type),
  )
  const visibleClassrooms = computed(() =>
    props.classrooms.filter((room) => room.gradeId === values.gradeId),
  )
  const isOffline = computed(() => values.deliveryMode === 'OFFLINE')
  const chosenPackage = computed(() =>
    isOffline.value
      ? null
      : (props.packages.find((item) => item.id === values.packageId) ?? null),
  )
  const fixedEvent = computed(
    () =>
      (props.events ?? []).find((event) => event.id === props.fixedEventId) ??
      null,
  )

  watch(
    availableTypes,
    (options) => {
      if (options.length > 0 && !options.includes(values.type as ExamType)) {
        setFieldValue('type', options[0])
      }
    },
    { immediate: true },
  )
  watch(
    fixedEvent,
    (event) => {
      if (event !== null) {
        setFieldValue('type', event.type)
        setFieldValue('eventId', event.id)
      }
    },
    { immediate: true },
  )
  watch(
    () => values.type,
    (nextType) => {
      if (fixedEvent.value !== null) return
      setFieldValue('presetName', nextType ?? 'DAILY')
      if (categoryOf(nextType as ExamType) === 'EXAM') {
        setFieldValue('tokenMode', 'ROTATING')
        const matching = (props.events ?? []).filter(
          (event) => event.type === nextType,
        )
        if (!matching.some((event) => event.id === values.eventId)) {
          setFieldValue('eventId', matching[0]?.id ?? '')
        }
      } else {
        setFieldValue('eventId', '')
      }
    },
    { immediate: true },
  )
  watch(
    () => values.subjectId,
    () => setFieldValue('packageId', ''),
  )
  watch(
    () => values.deliveryMode,
    (mode) => {
      if (mode !== 'OFFLINE') return
      setFieldValue('packageId', '')
      setFieldValue('offlineKind', '')
      setFieldValue('maxScore', 100)
    },
  )
  watch(
    () => values.gradeId,
    () => setFieldValue('classroomIds', []),
  )

  const periodOptions = computed(() =>
    filteredEvents.value.map((event) => ({
      value: event.id,
      label: event.name,
    })),
  )
  const packageOptions = computed(() =>
    props.packages
      .filter(
        (item) => !values.subjectId || item.subjectId === values.subjectId,
      )
      .map((item) => ({ value: item.id, label: item.label })),
  )
  const subjectOptions = computed(() =>
    (props.subjects ?? []).map((item) => ({
      value: item.id,
      label: item.label,
    })),
  )

  const onSubmit = handleSubmit((form) => {
    emitSubmit(
      buildActivityCreatePayload(props.semesterId, form, chosenPackage.value),
    )
  })

  return {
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
  }
}
