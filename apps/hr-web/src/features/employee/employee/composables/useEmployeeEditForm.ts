import { computed, ref, watch, type Ref } from 'vue'
import { useForm } from '@mts241alikhlash/ui/form'
import { useAllEmploymentTypes } from '../../employment-type/composables/useEmploymentTypes'
import { useActivePositions } from '../../position/composables/usePositions'
import { employeeEditTypedSchema } from '../schemas/employeeSchemas'
import type { Employee, UpdateEmployeeInput } from '../types'
import { buildEmployeeUpdatePayload, resolvePositionChange } from '../utils'
import { usePositionCategoryFilter } from './usePositionCategoryFilter'

export function useEmployeeEditForm(options: {
  open: Ref<boolean>
  editData: Ref<Employee | null>
  onSave: (payload: {
    id: string
    data: UpdateEmployeeInput
    positionChange: {
      employeeId: string
      positionId: string
      oldPositionLinkId: string | null
    } | null
  }) => void
}) {
  const showConfirmAlert = ref(false)
  const originalPositionId = ref('')
  const originalPositionLinkId = ref<string | null>(null)

  const employmentTypesQuery = useAllEmploymentTypes()
  const positionsQuery = useActivePositions()
  const employmentTypes = computed(() => employmentTypesQuery.data.value ?? [])
  const positions = computed(() => positionsQuery.data.value ?? [])
  const { categoryId, categoryOptions, filteredPositions } =
    usePositionCategoryFilter(positions)

  const { handleSubmit, resetForm, setFieldValue } = useForm({
    validationSchema: employeeEditTypedSchema,
    initialValues: {
      nip: '',
      nuptk: '',
      employmentTypeId: '',
      positionId: '',
    },
  })

  watch(
    () => [options.open.value, options.editData.value] as const,
    ([isOpen, data]) => {
      if (!isOpen) return
      showConfirmAlert.value = false
      const primaryPos = data?.positions?.find((ep) => ep.isPrimary)
      originalPositionId.value = primaryPos?.position?.id ?? ''
      originalPositionLinkId.value = primaryPos?.id ?? null
      categoryId.value = primaryPos?.position?.category?.id ?? ''
      resetForm({
        values: {
          nip: data?.nip ?? '',
          nuptk: data?.nuptk ?? '',
          employmentTypeId:
            data?.employmentTypeId ?? data?.employmentType?.id ?? '',
          positionId: primaryPos?.position?.id ?? '',
        },
      })
    },
    { immediate: true },
  )

  const requestConfirm = handleSubmit(() => {
    showConfirmAlert.value = true
  })

  const confirmSave = handleSubmit((values) => {
    showConfirmAlert.value = false
    const target = options.editData.value
    if (!target) return
    const data = buildEmployeeUpdatePayload(values, target)
    const positionChange = resolvePositionChange(
      target.id,
      values.positionId ?? '',
      originalPositionId.value,
      originalPositionLinkId.value,
    )
    options.onSave({ id: target.id, data, positionChange })
  })

  return {
    showConfirmAlert,
    employmentTypes,
    categoryId,
    categoryOptions,
    filteredPositions,
    clearPosition: () => setFieldValue('positionId', ''),
    setCategory: (value: string) => {
      categoryId.value = value
      setFieldValue('positionId', '')
    },
    requestConfirm,
    confirmSave,
  }
}
