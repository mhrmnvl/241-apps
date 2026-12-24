import * as z from 'zod'

export const rdmAccountSchema = z.object({
  username: z.string().trim().min(1, 'Username RDM wajib diisi.'),
  password: z.string().min(1, 'Kata sandi RDM wajib diisi.'),
})

export type RdmAccountFormValues = z.infer<typeof rdmAccountSchema>
