import { findActive } from '@mts241alikhlash/web-shared/utils/academic-period'
import { todayWib } from '@mts241alikhlash/web-shared/utils/format'
import { computed, ref, watch } from 'vue'
import { useForm } from '@mts241alikhlash/ui/form'
import type { AcceptableValue } from '@mts241alikhlash/ui/select'
import type {
  AcademicYearRefItem,
  BulkSppPayload,
  ClassroomRefItem,
  FeeTypeItem,
  SemesterRefItem,
  StudentRefItem,
} from '../../shared/types'
import { bulkSppFormSchema, type BulkTargetMode } from '../schemas/billSchemas'

interface BulkSppFormProps {
  open: boolean
  feeTypes: FeeTypeItem[]
  academicYears: AcademicYearRefItem[]
  semesters: SemesterRefItem[]
  classrooms: ClassroomRefItem[]
  students: StudentRefItem[]
}

export function useBulkSppForm(
  props: BulkSppFormProps,
  onEmitSubmit: (payload: BulkSppPayload) => void,
) {
  const studentSearch = ref('')

  const monthlyFeeTypes = computed(() =>
    props.feeTypes.filter((ft) => ft.isActive && ft.billingCycle === 'MONTHLY'),
  )

  const { handleSubmit, resetForm, values, setFieldValue, errors } = useForm({
    validationSchema: bulkSppFormSchema,
    initialValues: {
      feeTypeId: '',
      academicYearId: '',
      semesterId: '',
      periodMonth: String(Number(todayWib().slice(5, 7))),
      periodYear: Number(todayWib().slice(0, 4)),
      issueDate: todayWib(),
      dueDate: '',
      targetMode: 'ALL' as BulkTargetMode,
      gradeId: '',
      classroomId: '',
      userIds: [] as string[],
      note: '',
    },
  })

  const filteredSemesters = computed(() => {
    if (!values.academicYearId) return props.semesters
    return props.semesters.filter(
      (sem) => sem.academicYearId === values.academicYearId,
    )
  })

  const filteredClassrooms = computed(() => {
    if (!values.academicYearId) return props.classrooms
    return props.classrooms.filter(
      (cls) => cls.academicYearId === values.academicYearId,
    )
  })

  const filteredStudents = computed(() => {
    const active = props.students.filter((stu) => stu.status === 'ACTIVE')
    const keyword = studentSearch.value.trim().toLocaleLowerCase('id')
    if (!keyword) return active
    return active.filter(
      (stu) =>
        (stu.fullName ?? '').toLocaleLowerCase('id').includes(keyword) ||
        stu.nis.toLocaleLowerCase('id').includes(keyword),
    )
  })

  watch(
    () => props.open,
    (isOpen) => {
      if (!isOpen) return
      const today = todayWib()
      studentSearch.value = ''
      resetForm({
        values: {
          feeTypeId: monthlyFeeTypes.value[0]?.id ?? '',
          academicYearId: findActive(props.academicYears)?.id ?? '',
          semesterId: '',
          periodMonth: String(Number(today.slice(5, 7))),
          periodYear: Number(today.slice(0, 4)),
          issueDate: today,
          dueDate: '',
          targetMode: 'ALL',
          gradeId: '',
          classroomId: '',
          userIds: [],
          note: '',
        },
      })
    },
    { immediate: true },
  )

  function handleAcademicYearChange(nextValue: AcceptableValue) {
    const nextYearId = typeof nextValue === 'string' ? nextValue : ''
    setFieldValue('academicYearId', nextYearId)
    if (
      values.semesterId &&
      !props.semesters.some(
        (sem) =>
          sem.id === values.semesterId && sem.academicYearId === nextYearId,
      )
    ) {
      setFieldValue('semesterId', '')
    }
    if (
      values.classroomId &&
      !props.classrooms.some(
        (cls) =>
          cls.id === values.classroomId && cls.academicYearId === nextYearId,
      )
    ) {
      setFieldValue('classroomId', '')
    }
  }

  function selectTargetMode(mode: BulkTargetMode) {
    setFieldValue('targetMode', mode)
    if (mode !== 'GRADE') setFieldValue('gradeId', '')
    if (mode !== 'CLASSROOM') setFieldValue('classroomId', '')
    if (mode !== 'MANUAL') setFieldValue('userIds', [])
  }

  function toggleManualStudent(payload: { userId: string; checked: boolean }) {
    const current = new Set(values.userIds ?? [])
    if (payload.checked) current.add(payload.userId)
    else current.delete(payload.userId)
    setFieldValue('userIds', [...current])
  }

  const onSubmit = handleSubmit((form) => {
    onEmitSubmit({
      feeTypeId: form.feeTypeId,
      academicYearId: form.academicYearId,
      semesterId: form.semesterId || null,
      periodYear: Number(form.periodYear),
      periodMonth: Number(form.periodMonth),
      ...(form.issueDate ? { issueDate: form.issueDate } : {}),
      dueDate: form.dueDate || null,
      ...(form.targetMode === 'GRADE' ? { gradeId: form.gradeId } : {}),
      ...(form.targetMode === 'CLASSROOM'
        ? { classroomId: form.classroomId }
        : {}),
      ...(form.targetMode === 'MANUAL' ? { userIds: form.userIds } : {}),
      note: form.note?.trim() || null,
    })
  })

  return {
    studentSearch,
    monthlyFeeTypes,
    values,
    errors,
    filteredSemesters,
    filteredClassrooms,
    filteredStudents,
    handleAcademicYearChange,
    selectTargetMode,
    toggleManualStudent,
    onSubmit,
  }
}
