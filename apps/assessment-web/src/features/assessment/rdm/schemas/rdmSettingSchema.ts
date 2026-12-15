import * as z from 'zod'
import { ASSESSMENT_TYPES } from '@/features/assessment/assessment-item'

const assessmentTypeSchema = z.enum(ASSESSMENT_TYPES)

export const rdmSettingSchema = z
  .object({
    sumatifTypes: z
      .array(assessmentTypeSchema)
      .min(1, 'Pilih minimal satu jenis penilaian untuk Sumatif'),
    sasType: assessmentTypeSchema,
  })
  .refine((data) => !data.sumatifTypes.includes(data.sasType), {
    message: 'Jenis penilaian SAS tidak boleh juga dipakai untuk Sumatif',
    path: ['sumatifTypes'],
  })

export type RdmSettingFormValues = z.infer<typeof rdmSettingSchema>
