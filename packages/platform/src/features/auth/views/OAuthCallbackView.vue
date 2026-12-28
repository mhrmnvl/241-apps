<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { ArrowLeft, ExternalLink, LogOut, RotateCw } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import AuthLogo from '../components/AuthLogo.vue'
import { authConfig } from '../config'
import { authService, authSessionService, useAuthStore } from '../index'
import { googleSignIn } from '../services/googleSignIn'
import { ssoService } from '../services/ssoService'
import { CALLBACK_STATES } from './oauthCallbackStates'
import type { CallbackState } from './oauthCallbackStates'

const REDIRECT_DELAY_MS = 1200

const route = useRoute()
const router = useRouter()
const store = useAuthStore()

const state = ref<CallbackState>('working')
const isExiting = ref(false)

const shown = computed(() => CALLBACK_STATES[state.value])
const isPendingState = computed(
  () => state.value === 'working' || state.value === 'incomplete',
)
const accountsHomeHref = computed(() => ssoService.accountsUrl('/'))

async function handleSignOutAndExit() {
  isExiting.value = true
  try {
    await authService.logoutUser()
    window.location.assign(ssoService.accountsUrl('/login'))
  } catch {
    isExiting.value = false
  }
}

async function finishSsoSignIn(code: string) {
  const target = await ssoService.completeSignIn(code, route.query.state)
  if (target) await router.replace(target)
  else state.value = 'sso-failed'
}

async function restoreUser(): Promise<boolean> {
  if (!(await authService.restoreSession())) return false
  if (!store.user) {
    const hydrated = authSessionService.hydrateUser()
    if (hydrated) store.setUser(hydrated)
  }
  return true
}

async function proceed() {
  const { code, oauthOutcome, profileIncomplete } = route.query
  if (typeof code === 'string') return finishSsoSignIn(code)

  if (oauthOutcome === 'staff-account' || oauthOutcome === 'signup-disabled') {
    state.value = oauthOutcome
    return
  }

  if (!(await restoreUser())) {
    state.value = 'outage'
    return
  }

  if (oauthOutcome === 'signup-created' || oauthOutcome === 'signup-existing') {
    await authConfig.value.ensureApplicantApplication()
    await router.replace({ name: 'applicant-form' })
    return
  }

  if (!store.user?.roles.length) {
    state.value = 'unknown-account'
    return
  }

  const target = googleSignIn.takeTarget()
  if (profileIncomplete === 'true') {
    state.value = 'incomplete'
    setTimeout(() => void router.replace(target), REDIRECT_DELAY_MS)
    return
  }

  await router.replace(target)
}

onMounted(proceed)
</script>

<template>
  <div
    class="flex min-h-svh flex-col items-center justify-center bg-muted/40 p-6"
  >
    <div
      class="w-full max-w-md rounded-2xl border bg-card p-6 text-center shadow-sm sm:p-8"
      :role="isPendingState ? 'status' : 'alert'"
    >
      <div class="mb-6 flex items-center justify-center gap-2.5">
        <AuthLogo size="sm" />
        <span class="text-sm font-semibold tracking-tight text-foreground">
          {{ authConfig.appTitle }}
        </span>
      </div>

      <div
        class="mx-auto mb-4 flex size-12 items-center justify-center rounded-full ring-1"
        :class="shown.tone"
        aria-hidden="true"
      >
        <component
          :is="shown.icon"
          class="size-5"
          :class="isPendingState && 'animate-spin'"
        />
      </div>

      <h1 class="text-xl font-semibold tracking-tight text-foreground">
        {{ shown.heading }}
      </h1>
      <p
        class="mt-2 text-sm leading-relaxed text-muted-foreground text-balance"
      >
        {{ shown.description }}
      </p>

      <div
        v-if="!isPendingState"
        class="mt-6 flex flex-col gap-2.5"
      >
        <Button
          v-if="state === 'sso-failed'"
          type="button"
          class="w-full cursor-pointer"
          @click="ssoService.startSignIn(authConfig.homeRoute)"
        >
          <RotateCw aria-hidden="true" />
          Coba Masuk Lagi
        </Button>

        <Button
          v-else-if="state === 'signup-disabled'"
          type="button"
          class="w-full cursor-pointer"
          @click="router.replace({ name: 'landing' })"
        >
          <ArrowLeft aria-hidden="true" />
          Kembali ke Beranda
        </Button>

        <Button
          v-else
          type="button"
          class="w-full cursor-pointer"
          @click="router.replace({ name: 'login' })"
        >
          <ArrowLeft aria-hidden="true" />
          Kembali ke Halaman Masuk
        </Button>

        <Button
          as-child
          variant="outline"
          class="w-full"
        >
          <a :href="accountsHomeHref">
            <ExternalLink aria-hidden="true" />
            Ke Portal Akun
          </a>
        </Button>

        <Button
          v-if="state === 'sso-failed' || state === 'outage'"
          type="button"
          variant="ghost"
          class="w-full cursor-pointer text-muted-foreground"
          :disabled="isExiting"
          @click="handleSignOutAndExit"
        >
          <LogOut aria-hidden="true" />
          {{ isExiting ? 'Mengalihkan...' : 'Keluar & Ganti Akun' }}
        </Button>
      </div>
    </div>
  </div>
</template>
