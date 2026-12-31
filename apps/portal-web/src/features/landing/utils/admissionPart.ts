import type { PublicAdmission } from '../types'

export function hasAdmissionPart(
  admission: PublicAdmission | undefined,
): boolean {
  if (!admission) return false
  const { steps, documents, waves } = admission
  return steps.length > 0 || documents.length > 0 || Array.isArray(waves)
}
