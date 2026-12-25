import { shallowRef } from 'vue'
import type { SchoolIdentityProvider } from './types'

interface ProfileConfig {
  schoolIdentityProvider?: SchoolIdentityProvider
}

export const profileConfig = shallowRef<ProfileConfig>({})

export function configureProfile(config: ProfileConfig) {
  profileConfig.value = config
}
