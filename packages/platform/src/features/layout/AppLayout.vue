<script setup lang="ts">
import AppSidebar from './AppSidebar.vue'
import { authConfig } from '../auth/config'
import HeaderBreadcrumbs from './HeaderBreadcrumbs.vue'
import HeaderSearch from './HeaderSearch.vue'
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from '@mts241alikhlash/ui/dialog'
import { ChangePasswordSection } from '../profile'
import { NavUser } from '@mts241alikhlash/ui'
import {
  SidebarInset,
  SidebarProvider,
  SidebarTrigger,
} from '@mts241alikhlash/ui/sidebar'
import { TooltipProvider } from '@mts241alikhlash/ui/tooltip'
import { useAuthSession } from '../auth'
import type { MenuSection } from '@mts241alikhlash/web-shared/types/menu.types'
import { useMenuVisibility } from '@mts241alikhlash/web-shared/composables/useMenuVisibility'
import { Menu } from '@lucide/vue'
import { useRoute, useRouter } from 'vue-router'
import type { BreadcrumbItemType } from '@mts241alikhlash/web-shared/types/breadcrumb.types'
import { provideBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import { computed, ref } from 'vue'

const { user, permissions, logoutUser } = useAuthSession()
const router = useRouter()
const isPasswordDialogOpen = ref(false)

const ROLE_LABELS: Record<string, string> = {
  SUPER_ADMIN: 'Super Admin',
  ADMIN: 'Administrator',
  TEACHER: 'Guru',
  STUDENT: 'Siswa',
}

const displayName = computed(() => user.value?.name?.trim() ?? 'Pengguna')

const displayRole = computed(() => {
  const roles = user.value?.roles ?? []
  if (roles.length === 0) return 'Akun'
  return roles.map((r) => ROLE_LABELS[r] ?? r).join(', ')
})

const userData = computed(() => ({
  name: displayName.value,
  email: displayRole.value,
  avatar: user.value?.avatarUrl ?? '',
}))

function openPasswordDialog() {
  isPasswordDialogOpen.value = true
}

async function handleLogout() {
  await logoutUser()
  await router.push({ name: 'login' })
}

function handleViewProfile() {
  void router.push({ name: 'profile-view' })
}

const props = withDefaults(
  defineProps<{
    breadcrumbs?: BreadcrumbItemType[]
    menuSections: MenuSection[]
    permissionsFor?: (codes: string[]) => string[]
  }>(),
  {
    breadcrumbs: () => [],
    permissionsFor: (codes: string[]) => codes,
  },
)

const route = useRoute()
const breadcrumbOverride = provideBreadcrumbs()

const resolvedBreadcrumbs = computed<BreadcrumbItemType[]>(() =>
  props.breadcrumbs.length > 0
    ? props.breadcrumbs
    : (breadcrumbOverride.value ?? route.meta.breadcrumbs ?? []),
)

const { filteredSections } = useMenuVisibility(
  () => props.menuSections,
  () => props.permissionsFor(permissions.value),
)
</script>

<template>
  <SidebarProvider class="h-svh">
    <TooltipProvider :delay-duration="100">
      <AppSidebar
        variant="floating"
        :menu-sections="filteredSections"
      >
        <template #header>
          <slot name="app-switcher" />
        </template>
      </AppSidebar>
      <SidebarInset class="flex h-svh min-w-0 flex-1 flex-col overflow-hidden">
        <header
          data-app-topbar
          class="relative mr-2 ml-2 md:ml-0 mt-2 mb-2 flex h-10 shrink-0 items-center gap-2 rounded-lg border border-border bg-card/85 px-3 shadow-xs backdrop-blur-md"
        >
          <SidebarTrigger
            class="size-8 shrink-0 md:hidden"
            aria-label="Buka menu"
          >
            <Menu class="size-4" />
          </SidebarTrigger>
          <div class="hidden md:flex min-w-0 items-center">
            <slot name="breadcrumb">
              <HeaderBreadcrumbs :items="resolvedBreadcrumbs" />
            </slot>
          </div>
          <div
            class="pointer-events-auto absolute left-1/2 flex -translate-x-1/2 items-center justify-center md:hidden"
          >
            <slot name="mobile-logo">
              <slot name="app-switcher">
                <img
                  :src="authConfig.logoSrc"
                  :alt="authConfig.logoAlt"
                  class="size-7 rounded-md object-contain"
                />
              </slot>
            </slot>
          </div>
          <div class="ml-auto flex shrink-0 items-center gap-2">
            <HeaderSearch :menu-sections="filteredSections" />

            <NavUser
              compact
              :user="userData"
              @view-profile="handleViewProfile"
              @change-password="openPasswordDialog"
              @logout="handleLogout"
            />
          </div>
        </header>
        <div
          data-app-scroll
          class="flex min-h-0 min-w-0 flex-1 flex-col overflow-auto px-2 md:pl-0 md:pr-2 pb-2"
        >
          <slot><RouterView /></slot>
        </div>
      </SidebarInset>
    </TooltipProvider>
  </SidebarProvider>

  <Dialog v-model:open="isPasswordDialogOpen">
    <DialogContent class="max-h-[calc(100dvh-2rem)] overflow-y-auto">
      <DialogHeader>
        <DialogTitle>Ganti Kata Sandi</DialogTitle>
        <DialogDescription
          >Masukkan password saat ini dan password baru untuk akun
          Anda.</DialogDescription
        >
      </DialogHeader>

      <ChangePasswordSection v-if="isPasswordDialogOpen" />
    </DialogContent>
  </Dialog>
</template>
