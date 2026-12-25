import { computed, ref, watch, type Ref } from 'vue'
import { useForm } from '@mts241alikhlash/ui/form'
import {
  buildLeaveTypePayload,
  leaveTypeTypedSchema,
} from '../schemas/leaveTypeSchema'
import type {
  CreateLeaveTypeInput,
  LeaveAppliesTo,
  LeaveTreatment,
  LeaveType,
  UpdateLeaveTypeInput,
} from '../types'

export function useLeaveTypeForm(options: {
  open: Ref<boolean>
  initialData: Ref<LeaveType | null>
  onSubmit: (payload: CreateLeaveTypeInput & UpdateLeaveTypeInput) => void
}) {
  const isEdit = computed(() => Boolean(options.initialData.value))
  const lastQuota = ref<number | undefined>(undefined)

  const { handleSubmit, resetForm, setFieldValue, values } = useForm({
    validationSchema: leaveTypeTypedSchema,
    initialValues: {
      code: '',
      name: '',
      treatment: 'ON_LEAVE' as LeaveTreatment,
      appliesTo: 'EMPLOYEE' as LeaveAppliesTo,
      consumesQuota: false,
      annualQuota: undefined as number | undefined,
      requiresDocument: false,
      isActive: true,
    },
  })

  watch(
    () => [options.open.value, options.initialData.value] as const,
    ([isOpen, item]) => {
      if (!isOpen) return
      lastQuota.value = item?.annualQuota ?? undefined
      resetForm({
        values: item
          ? {
              code: item.code,
              name: item.name,
              treatment: item.treatment,
              appliesTo: item.appliesTo,
              consumesQuota: item.consumesQuota,
              annualQuota: item.annualQuota ?? undefined,
              requiresDocument: item.requiresDocument,
              isActive: item.isActive,
            }
          : {
              code: '',
              name: '',
              treatment: 'ON_LEAVE',
              appliesTo: 'EMPLOYEE',
              consumesQuota: false,
              annualQuota: undefined,
              requiresDocument: false,
              isActive: true,
            },
      })
    },
    { immediate: true },
  )

  function toggleConsumesQuota(next: boolean) {
    setFieldValue('consumesQuota', next)
    if (!next) {
      const parsed = Number(values.annualQuota)
      if (Number.isFinite(parsed) && parsed > 0) {
        lastQuota.value = parsed
      }
      setFieldValue('annualQuota', undefined)
    } else if (lastQuota.value !== undefined) {
      setFieldValue('annualQuota', lastQuota.value)
    }
  }

  const submit = handleSubmit((form) => {
    options.onSubmit(buildLeaveTypePayload(form))
  })

  return { isEdit, values, toggleConsumesQuota, submit }
}
