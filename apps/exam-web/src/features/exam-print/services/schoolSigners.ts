import type { components } from '@mts241alikhlash/employee-api'
import { employeeClient, unwrap } from '@/shared/api/clients'

export interface SchoolSigners {
  principal: string | null
  curriculum: string | null
}

export const NO_SIGNERS: SchoolSigners = { principal: null, curriculum: null }

const SIGNER_OF: Partial<
  Record<components['schemas']['OfficialCode'], keyof SchoolSigners>
> = {
  PRINCIPAL: 'principal',
  VICE_PRINCIPAL_CURRICULUM: 'curriculum',
}

export async function loadSchoolSigners(): Promise<SchoolSigners> {
  const officials = await unwrap(
    employeeClient.GET('/employees/officials', {
      params: { query: { codes: Object.keys(SIGNER_OF).join(',') } },
    }),
  )
  const signers = { ...NO_SIGNERS }
  for (const official of officials) {
    const signer = SIGNER_OF[official.code]
    if (signer) signers[signer] ??= official.name
  }
  return signers
}
