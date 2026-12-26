import * as z from 'zod'

export const RDM_MAX_SUMMATIVE_ITEMS = 15

export function validateRdmTemplateFile(file: File | null): string | null {
  if (!file || !/\.xlsx$/i.test(file.name)) {
    return 'Pilih file template RDM (.xlsx)'
  }
  return null
}

export function buildRdmFillSchema(getSasCount: () => number) {
  return z
    .object({
      templateKind: z.enum(['summative', 'sas']),
      itemIds: z.array(z.string()),
    })
    .superRefine((data, ctx) => {
      if (data.templateKind === 'summative') {
        if (data.itemIds.length < 1) {
          ctx.addIssue({
            code: 'custom',
            path: ['itemIds'],
            message: 'Pilih minimal satu penilaian',
          })
        } else if (data.itemIds.length > RDM_MAX_SUMMATIVE_ITEMS) {
          ctx.addIssue({
            code: 'custom',
            path: ['itemIds'],
            message: `Maksimal ${RDM_MAX_SUMMATIVE_ITEMS} penilaian per file RDM`,
          })
        }
      } else if (getSasCount() !== 1) {
        ctx.addIssue({
          code: 'custom',
          path: ['itemIds'],
          message: `Template SAS membutuhkan tepat satu penilaian SAS (saat ini ada ${getSasCount()}).`,
        })
      }
    })
}

export type RdmFillFormValues = z.infer<ReturnType<typeof buildRdmFillSchema>>
