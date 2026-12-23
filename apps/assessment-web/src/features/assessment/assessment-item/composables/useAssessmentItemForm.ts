import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { todayWib } from '@mts241alikhlash/web-shared/utils/format'
import { computed, ref, watch } from 'vue'
import { toast } from 'vue-sonner'
import { toTypedSchema, useForm } from '@mts241alikhlash/ui/form'
import type { TeachingAssignment } from '@/features/lookup/teaching-assignment'
import { assessmentItemApi } from '../api/assessmentItemApi'
import {
  assessmentItemSchema,
  type AssessmentItemFormValues,
} from '../schemas/assessmentItemSchema'
import type { AssessmentItem, AssessmentType } from '../types'

export function useAssessmentItemForm(options: {
  assignments: () => TeachingAssignment[]
  gradeIdForClassroom: (classroomId: string | null) => string | null
  initialClassroomId: () => string | null
  initialSubjectId: () => string | null
  editData?: () => AssessmentItem | null
  isOpen?: () => boolean
  defaultType?: () => AssessmentType
  onSuccess?: () => void | Promise<void>
}) {
  const isSaving = ref(false)
  const formError = ref<string | null>(null)

  const form = useForm<AssessmentItemFormValues>({
    validationSchema: toTypedSchema(assessmentItemSchema),
    initialValues: {
      gradeId: '',
      classroomId: '',
      subjectId: '',
      name: '',
      type: options.defaultType?.() ?? 'DAILY',
      weight: 1,
      maxScore: 100,
      material: '',
      kktp: null,
      assessmentDate: todayWib(),
    },
  })

  watch(
    [() => options.isOpen?.() ?? true, () => options.editData?.()],
    ([isOpen, data]) => {
      if (isOpen === false) return
      formError.value = null
      if (data) {
        const assignment = options
          .assignments()
          .find((a) => a.id === data.teachingAssignmentId)
        const classroomId =
          assignment?.classroomId ??
          data.teachingAssignment?.classroom?.id ??
          data.teachingAssignmentId
        form.setValues({
          gradeId: options.gradeIdForClassroom(classroomId) ?? classroomId,
          classroomId,
          subjectId:
            assignment?.subjectId ??
            data.teachingAssignment?.subject?.id ??
            data.teachingAssignmentId,
          name: data.name,
          type: data.type,
          weight: data.weight,
          maxScore: data.maxScore,
          material: data.material ?? '',
          kktp: data.kktp ?? null,
          assessmentDate: data.assessmentDate ?? '',
        })
      } else {
        const initialClassroom = options.initialClassroomId()
        form.resetForm({
          values: {
            gradeId: options.gradeIdForClassroom(initialClassroom) ?? '',
            classroomId: initialClassroom ?? '',
            subjectId: options.initialSubjectId() ?? '',
            name: '',
            type: options.defaultType?.() ?? 'DAILY',
            weight: 1,
            maxScore: 100,
            material: '',
            kktp: null,
            assessmentDate: todayWib(),
          },
        })
      }
    },
    { immediate: true },
  )

  const isEditing = computed(() => Boolean(options.editData?.()))

  const showRenameWarning = computed(() => {
    const editItem = options.editData?.()
    if (!editItem) return false
    const hasScores =
      (editItem.gradedCount ?? 0) > 0 ||
      (editItem._count?.studentScores ?? 0) > 0
    if (!hasScores) return false
    const typedName = (form.values.name ?? '').trim().toLowerCase()
    return typedName !== editItem.name.trim().toLowerCase()
  })

  const onSubmit = form.handleSubmit(
    async (values: AssessmentItemFormValues) => {
      const editItem = options.editData?.()
      const trimmedMaterial = (values.material ?? '').trim()
      const fields = {
        name: values.name,
        type: values.type,
        weight: values.weight,
        maxScore: values.maxScore,
        material: trimmedMaterial.length > 0 ? trimmedMaterial : null,
        kktp: values.kktp ?? null,
        assessmentDate: values.assessmentDate || null,
      }

      const targetAssignment = editItem
        ? undefined
        : options
            .assignments()
            .find(
              (a) =>
                a.classroomId === values.classroomId &&
                a.subjectId === values.subjectId,
            )

      if (!editItem && !targetAssignment) {
        formError.value =
          'Belum ada jadwal mengajar untuk kelas dan mata pelajaran ini.'
        return
      }

      isSaving.value = true
      formError.value = null
      try {
        if (editItem) {
          await assessmentItemApi.update(editItem.id, fields)
          toast.success('Tugas berhasil diperbarui.')
        } else {
          await assessmentItemApi.create({
            ...fields,
            teachingAssignmentId: targetAssignment!.id,
          })
          toast.success('Tugas berhasil ditambahkan.')
        }
        if (options.onSuccess) {
          await options.onSuccess()
        }
        form.resetForm()
      } catch (err) {
        formError.value = readServiceError(
          err,
          'Gagal menyimpan data tugas.',
        )
      } finally {
        isSaving.value = false
      }
    },
  )

  return {
    form,
    isSaving,
    formError,
    isEditing,
    showRenameWarning,
    onSubmit,
  }
}
