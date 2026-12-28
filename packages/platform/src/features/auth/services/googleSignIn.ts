import type { LocationQuery } from 'vue-router'
import { authApi } from '../api/authApi'
import { authConfig } from '../config'
import { safeTarget, signInTarget } from './ssoService'

const TARGET_KEY = 'google_target'

export const googleSignIn = {
  start(query: LocationQuery): void {
    window.sessionStorage.setItem(TARGET_KEY, signInTarget(query))
    window.location.assign(authApi.googleStartUrl(window.location.origin))
  },

  takeTarget(): string {
    const target = window.sessionStorage.getItem(TARGET_KEY) ?? ''
    window.sessionStorage.removeItem(TARGET_KEY)
    return safeTarget(target, authConfig.value.homeRoute)
  },
}
