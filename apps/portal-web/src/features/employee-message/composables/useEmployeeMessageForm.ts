import { usePublishingForm } from '@/features/publishing'
import { employeeMessageFeature } from '../employeeMessageFeature'
import { employeeMessageSchema } from '../schemas/employeeMessageSchema'

export function useEmployeeMessageForm() {
  return usePublishingForm({
    feature: employeeMessageFeature,
    schema: employeeMessageSchema,
    emptyValues: { employeeId: '', message: '' },
    toValues: ({ employeeId, message }) => ({ employeeId, message }),
    toBody: (values) => values,
  })
}
