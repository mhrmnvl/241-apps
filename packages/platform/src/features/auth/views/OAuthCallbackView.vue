<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import {
  AlertTriangle,
  ArrowLeft,
  ExternalLink,
  Loader2,
  LogOut,
  RotateCw,
  ShieldAlert,
  UserX,
  WifiOff,
} from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import AuthLogo from '../components/AuthLogo.vue'
import { authConfig } from '../config'
import { authService, authSessionService, useAuthStore } from '../index'
import { ssoService } from '../services/ssoService'

type CallbackState =
  | 'working'
  | 'unknown-account'
  | 'outage'
  | 'incomplete'
  | 'signup-disabled'
  | 'staff-account'
  | 'sso-failed'

const route = useRoute()
const router = useRouter()
const store = useAuthStore()

const state = ref<CallbackState>('working')
const errorMessage = ref('')
const isExiting = ref(false)

const isPendingState = computed(
  () => state.value === 'working' || state.value === 'incomplete',
)

const heading = computed(() => {
  switch (state.value) {
    case 'unknown-account':
      return 'Akun belum terdaftar'
    case 'outage':
      return 'Layanan tidak tersedia'
    case 'incomplete':
      return 'Melengkapi data'
    case 'signup-disabled':
      return 'Pendaftaran dengan Google belum dibuka'
    case 'staff-account':
      return 'Gunakan akun sekolah'
    case 'sso-failed':
      return 'Sesi masuk tidak valid'
    default:
      return 'Menyelesaikan masuk'
  }
})

const description = computed(() => {
  switch (state.value) {
    case 'unknown-account':
      return 'Email Google ini belum terhubung ke akun mana pun. Hubungi admin sekolah untuk didaftarkan lebih dulu.'
    case 'outage':
      return errorMessage.value
    case 'incomplete':
      return 'Akun Anda aktif, tetapi data pendaftaran belum lengkap. Mengalihkan ke formulir.'
    case 'signup-disabled':
      return 'Pendaftaran akun baru sedang tidak dibuka. Hubungi admin sekolah untuk informasi pendaftaran.'
    case 'staff-account':
      return 'Akun Google ini milik staf. Masuk lewat tombol "Masuk sebagai staf".'
    case 'sso-failed':
      return 'Tautan masuk sudah dipakai, kedaluwarsa, atau ditolak server. Silakan coba masuk lagi atau kembali ke Portal Akun.'
    default:
      return 'Mohon tunggu sebentar, kami sedang memverifikasi sesi Anda.'
  }
})

const badgeTone = computed(() => {
  switch (state.value) {
    case 'working':
    case 'incomplete':
      return 'bg-primary/10 text-primary ring-primary/15'
    case 'sso-failed':
    case 'outage':
      return 'bg-destructive/10 text-destructive ring-destructive/15'
    default:
      return 'bg-warning/15 text-warning ring-warning/25'
  }
})

const statusIcon = computed(() => {
  switch (state.value) {
    case 'working':
    case 'incomplete':
      return Loader2
    case 'sso-failed':
      return ShieldAlert
    case 'outage':
      return WifiOff
    case 'unknown-account':
      return UserX
    default:
      return AlertTriangle
  }
})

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

function profileIncompleteFlag(): boolean {
  return route.query.profileIncomplete === 'true'
}

function oauthOutcome(): string | undefined {
  const value = route.query.oauthOutcome
  return typeof value === 'string' ? value : undefined
}

function homeTarget(): string {
  return authConfig.value.homeRoute
}

async function proceedSignUp() {
  const restored = await authService.restoreSession()

  if (!restored) {
    state.value = 'outage'
    errorMessage.value =
      'Sesi tidak dapat dipulihkan. Coba masuk lagi atau hubungi admin.'
    return
  }

  if (!store.user) {
    const hydrated = authSessionService.hydrateUser()
    if (hydrated) store.setUser(hydrated)
  }

  await authConfig.value.ensureApplicantApplication()
  void router.replace({ name: 'applicant-form' })
}

async function proceed() {
  if (typeof route.query.code === 'string') {
    const target = await ssoService.completeSignIn(
      route.query.code,
      route.query.state,
    )
    if (target) {
      void router.replace(target)
      return
    }
    state.value = 'sso-failed'
    return
  }

  const outcome = oauthOutcome()

  if (outcome === 'staff-account') {
    state.value = 'staff-account'
    return
  }

  if (outcome === 'signup-disabled') {
    state.value = 'signup-disabled'
    return
  }

  if (outcome === 'signup-created' || outcome === 'signup-existing') {
    await proceedSignUp()
    return
  }

  const restored = await authService.restoreSession()

  if (!restored) {
    state.value = 'outage'
    errorMessage.value =
      'Sesi tidak dapat dipulihkan. Coba masuk lagi atau hubungi admin.'
    return
  }

  if (!store.user) {
    const hydrated = authSessionService.hydrateUser()
    if (hydrated) store.setUser(hydrated)
  }

  const roles = store.user?.roles ?? []
  if (roles.length === 0) {
    state.value = 'unknown-account'
    return
  }

  if (profileIncompleteFlag()) {
    state.value = 'incomplete'
    setTimeout(() => {
      void router.replace(homeTarget())
    }, 1200)
    return
  }

  void router.replace(homeTarget())
}

onMounted(proceed)
</script>

<template>
  <div
    class="flex min-h-svh flex-col items-center justify-center bg-muted/40 p-6"
  >
    <div
      class="w-full max-w-md rounded-2xl border bg-card p-6 text-center shadow-sm sm:p-8"
      role="status"
      aria-live="polite"
    >
      <div class="mb-6 flex items-center justify-center gap-2.5">
        <AuthLogo size="sm" />
        <span class="text-sm font-semibold tracking-tight text-foreground">
          {{ authConfig.appTitle }}
        </span>
      </div>

      <div
        class="mx-auto mb-4 flex size-12 items-center justify-center rounded-full ring-1"
        :class="badgeTone"
        aria-hidden="true"
      >
        <component
          :is="statusIcon"
          class="size-5"
          :class="isPendingState && 'animate-spin'"
        />
      </div>

      <h1 class="text-xl font-semibold tracking-tight text-foreground">
        {{ heading }}
      </h1>
      <p
        class="mt-2 text-sm leading-relaxed text-muted-foreground text-balance"
      >
        {{ description }}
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
