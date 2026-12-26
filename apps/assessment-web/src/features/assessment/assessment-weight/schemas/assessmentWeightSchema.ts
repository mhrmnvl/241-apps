import * as z from 'zod'
import { ASSESSMENT_WEIGHT_TOTAL, WEIGHT_PARTS } from '../types'

const weightRule = z
  .number({ error: 'Bobot harus berupa angka.' })
  .min(0, 'Bobot minimal 0%.')
  .max(100, 'Bobot maksimal 100%.')

export const assessmentWeightSchema = z
  .object({
    SUMMATIVE: weightRule,
    FINAL: weightRule,
  })
  .refine(
    (vals) =>
      WEIGHT_PARTS.reduce((sum, part) => sum + vals[part], 0) ===
      ASSESSMENT_WEIGHT_TOTAL,
    { message: 'Total bobot harus 100%.', path: ['FINAL'] },
  )
