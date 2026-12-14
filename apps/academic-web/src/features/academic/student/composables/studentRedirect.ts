import { studentProfilePath } from '@/shared/profileRoute'

export function resolvePostCreatePath(
  userId: string | null | undefined,
  canReadProfiles: boolean,
): string {
  if (canReadProfiles && userId) {
    return studentProfilePath(userId)
  }
  return '/student'
}
