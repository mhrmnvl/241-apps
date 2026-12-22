import { addressApi } from '../../address'
import { profileConfig } from '../config'
import type { AddressRecord } from '../types'

export async function loadAddresses(
  isViewingOther: boolean,
  targetId?: string,
): Promise<AddressRecord[]> {
  try {
    const res =
      isViewingOther && targetId
        ? await addressApi.getAddressesByUserId(targetId)
        : await addressApi.getMyAddresses()
    const data = res.data.data as AddressRecord | AddressRecord[] | null
    if (Array.isArray(data)) return data
    return data ? [data] : []
  } catch {
    return []
  }
}

export async function loadSchoolIdentity(context: {
  userId: string
  isOwnProfile: boolean
  roles: string[]
}) {
  const provider = profileConfig.value.schoolIdentityProvider
  if (!provider || !context.userId) return null
  try {
    return await provider(context)
  } catch {
    return null
  }
}
