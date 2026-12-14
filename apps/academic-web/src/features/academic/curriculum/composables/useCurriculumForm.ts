import { computed, ref, watch } from 'vue'
import { useForm } from '@mts241alikhlash/ui/form'
import { formatEntityName } from '@mts241alikhlash/web-shared/utils/utils'
import {
  curriculumFormSchema,
  initialCurriculumFormValues,
  resolveCurriculumAcademicYearId,
} from '../schemas/curriculumSchema'
import type { CurriculumFormValues } from '../schemas/curriculumSchema'
import type { AcademicYearRef, Curriculum } from '../types'

export function useCurriculumForm(options: {
  open: () => boolean
  academicYears: () => AcademicYearRef[]
  editData: () => Curriculum | null
  onSubmitValues: (values: CurriculumFormValues) => void
}) {
  const showConfirmAlert = ref(false)
  const pendingValues = ref<CurriculumFormValues | null>(null)
  const isEditing = computed(() => Boolean(options.editData()))

  const academicYearOptions = computed(() => {
    const items = options.academicYears().map((ay) => ({
      value: ay.id,
      label: formatEntityName(ay.name),
    }))
    const edit = options.editData()
    if (edit && !items.some((opt) => opt.value === edit.academicYearId)) {
      items.unshift({
        value: edit.academicYearId,
        label: formatEntityName(edit.academicYear.name),
      })
    }
    return items
  })

  const { values, handleSubmit, resetForm, setFieldValue } = useForm({
    validationSchema: curriculumFormSchema,
    initialValues: initialCurriculumFormValues(null, []),
  })

  watch(
    () => [options.open(), options.editData()] as const,
    ([isOpen, data]) => {
      if (!isOpen) return
      showConfirmAlert.value = false
      pendingValues.value = null
      resetForm({
        values: initialCurriculumFormValues(data, options.academicYears()),
      })
    },
    { immediate: true },
  )

  watch(options.academicYears, (years) => {
    if (!options.open() || options.editData() || values.academicYearId) return
    if (years.length > 0) {
      setFieldValue(
        'academicYearId',
        resolveCurriculumAcademicYearId(years),
        false,
      )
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
    academicYearOptions,
    showConfirmAlert,
    onSubmit,
    confirmSave,
  }
}
