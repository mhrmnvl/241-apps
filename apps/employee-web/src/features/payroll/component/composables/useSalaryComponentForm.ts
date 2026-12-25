import { computed, watch, type Ref } from 'vue'
import { useForm } from '@mts241alikhlash/ui/form'
import { DRIVABLE_TYPES } from '../../shared/labels'
import {
  buildSalaryComponentPayload,
  salaryComponentTypedSchema,
} from '../schemas/salaryComponentSchema'
import type {
  CreateSalaryComponentInput,
  SalaryComponent,
  SalaryComponentType,
  UpdateSalaryComponentInput,
} from '../types'

export function useSalaryComponentForm(options: {
  open: Ref<boolean>
  initialData: Ref<SalaryComponent | null>
  onSubmit: (
    payload: CreateSalaryComponentInput & UpdateSalaryComponentInput,
  ) => void
}) {
  const isEdit = computed(() => Boolean(options.initialData.value))

  const { handleSubmit, resetForm, values } = useForm({
    validationSchema: salaryComponentTypedSchema,
    initialValues: {
      code: '',
      name: '',
      type: 'ALLOWANCE' as SalaryComponentType,
      driver: undefined,
      isActive: true,
    },
  })

  const canBeDriven = computed(
    () => values.type !== undefined && DRIVABLE_TYPES.includes(values.type),
  )

  watch(
    () => [options.open.value, options.initialData.value] as const,
    ([isOpen, item]) => {
      if (!isOpen) return
      resetForm({
        values: item
          ? {
              code: item.code,
              name: item.name,
              type: item.type,
              driver: item.driver ?? undefined,
              isActive: item.isActive,
            }
          : {
              code: '',
              name: '',
              type: 'ALLOWANCE',
              driver: undefined,
              isActive: true,
            },
      })
    },
    { immediate: true },
  )

  const submit = handleSubmit((form) => {
    options.onSubmit(buildSalaryComponentPayload(form))
  })

  return { isEdit, canBeDriven, values, submit }
}
