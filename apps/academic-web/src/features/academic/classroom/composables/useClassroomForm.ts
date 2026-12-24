import { computed, ref, watch } from 'vue'
import { findActive } from '@mts241alikhlash/web-shared/utils/academic-period'
import { useForm } from '@mts241alikhlash/ui/form'
import type { AcademicYear } from '@/features/academic/academic-year'
import {
  classroomFormSchema,
  initialClassroomFormValues,
} from '../schemas/classroomSchemas'
import type { ClassroomFormValues } from '../schemas/classroomSchemas'
import type { Classroom } from '../types'

export function useClassroomForm(options: {
  open: () => boolean
  academicYears: () => AcademicYear[]
  editData: () => Classroom | null
  onSubmitValues: (values: ClassroomFormValues) => void
}) {
  const showConfirmAlert = ref(false)
  const pendingValues = ref<ClassroomFormValues | null>(null)
  const isEditing = computed(() => Boolean(options.editData()))

  const { values, handleSubmit, resetForm, setFieldValue } = useForm({
    validationSchema: classroomFormSchema,
    initialValues: initialClassroomFormValues(null, []),
  })

  watch(
    () => [options.open(), options.editData()] as const,
    ([isOpen, data]) => {
      if (!isOpen) return
      showConfirmAlert.value = false
      pendingValues.value = null
      resetForm({
        values: initialClassroomFormValues(data, options.academicYears()),
      })
    },
    { immediate: true },
  )

  watch(options.academicYears, (years) => {
    if (!options.open() || options.editData() || values.academicYearId) return
    if (years.length > 0) {
      setFieldValue('academicYearId', findActive(years)?.id ?? '', false)
    }
  })

  const onSubmit = handleSubmit((submitted) => {
    if (isEditing.value) {
      pendingValues.value = submitted
      showConfirmAlert.value = true
      return
    }
    options.onSubmitValues(submitted)
  })

  function confirmSave() {
    showConfirmAlert.value = false
    if (pendingValues.value) options.onSubmitValues(pendingValues.value)
  }

  return {
    isEditing,
    showConfirmAlert,
    onSubmit,
    confirmSave,
  }
}
