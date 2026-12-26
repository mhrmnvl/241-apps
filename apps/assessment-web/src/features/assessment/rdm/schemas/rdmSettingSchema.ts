import * as z from 'zod'
import { ASSESSMENT_TYPES } from '@/features/assessment/assessment-item'

const assessmentTypeSchema = z.enum(ASSESSMENT_TYPES)

export const rdmSettingSchema = z
  .object({
    summativeTypes: z
      .array(assessmentTypeSchema)
      .min(1, 'Pilih minimal satu jenis penilaian untuk Sumatif'),
    sasType: assessmentTypeSchema,
  })
  .refine((data) => !data.summativeTypes.includes(data.sasType), {
    message: 'Jenis penilaian SAS tidak boleh juga dipakai untuk Sumatif',
    path: ['summativeTypes'],
  })

export type RdmSettingFormValues = z.infer<typeof rdmSettingSchema>
