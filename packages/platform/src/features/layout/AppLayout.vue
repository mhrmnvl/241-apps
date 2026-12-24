<script setup lang="ts">
import AppSidebar from './AppSidebar.vue'
import { authConfig } from '../auth/config'
import {
  Breadcrumb,
  BreadcrumbItem,
  BreadcrumbLink,
  BreadcrumbList,
  BreadcrumbPage,
  BreadcrumbSeparator,
} from '@mts241alikhlash/ui/breadcrumb'
import { Button } from '@mts241alikhlash/ui/button'
import {
  CommandDialog,
  CommandEmpty,
  CommandGroup,
  CommandInput,
  CommandItem,
  CommandList,
} from '@mts241alikhlash/ui/command'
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
import type {
  MenuSection,
  SubMenuItem,
} from '@mts241alikhlash/web-shared/types/menu.types'
import { Menu, Search } from '@lucide/vue'
import { useRoute, useRouter } from 'vue-router'
import type { BreadcrumbItemType } from '@mts241alikhlash/web-shared/types/breadcrumb.types'
import { provideBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import { computed, ref } from 'vue'

const { user, logoutUser } = useAuthSession()
const router = useRouter()
const openSearch = ref(false)

const isPasswordDialogOpen = ref(false)

const ROLE_LABELS: Record<string, string> = {
  SUPER_ADMIN: 'Super Admin',
  ADMIN: 'Administrator',
  TEACHER: 'Guru',
  STUDENT: 'Siswa',
}

const displayName = computed(() => {
  const currentUser = user.value
  return (
    currentUser?.profile?.name?.trim() ??
    currentUser?.name?.trim() ??
    'Pengguna'
  )
})

const displayRole = computed(() => {
  const roles = user.value?.roles ?? []
  if (roles.length === 0) return 'Akun'
  return roles.map((r) => ROLE_LABELS[r] ?? r).join(', ')
})

const userData = computed(() => ({
  name: displayName.value,
  email: displayRole.value,
  avatar: user.value?.profile?.avatar ?? '',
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

function collectSearchLeaves(
  items: SubMenuItem[],
  prefix = '',
): { title: string; url: string }[] {
  const out: { title: string; url: string }[] = []
  for (const item of items) {
    const label = prefix ? `${prefix} · ${item.title}` : item.title
    if (item.items && item.items.length > 0) {
      out.push(...collectSearchLeaves(item.items, label))
    } else if (item.url && item.url !== '#') {
      out.push({ title: label, url: item.url })
    }
  }
  return out
}

const searchGroups = computed(() => {
  return props.menuSections
    .flatMap((section) =>
      section.items.map((group) => ({
        heading: group.title,
        items:
          group.items && group.items.length > 0
            ? collectSearchLeaves(group.items)
            : group.url && group.url !== '#'
              ? [{ title: group.title, url: group.url }]
              : [],
      })),
    )
    .filter((group) => group.items.length > 0)
})
</script>

<template>
  <SidebarProvider class="h-svh">
    <TooltipProvider :delay-duration="100">
      <AppSidebar
        variant="floating"
        :menu-sections="menuSections"
        :permissions-for="permissionsFor"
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
              <Breadcrumb class="min-w-0">
                <BreadcrumbList class="min-w-0 flex-nowrap">
                  <template v-if="resolvedBreadcrumbs.length > 0">
                    <template
                      v-for="(item, index) in resolvedBreadcrumbs"
                      :key="index"
                    >
                      <BreadcrumbItem
                        :class="{
                          'hidden md:block':
                            index < resolvedBreadcrumbs.length - 1,
                        }"
                      >
                        <BreadcrumbPage
                          v-if="index === resolvedBreadcrumbs.length - 1"
                          class="block max-w-28 truncate sm:max-w-xs"
                        >
                          {{ item.title }}
                        </BreadcrumbPage>
                        <BreadcrumbLink
                          v-else-if="item.href"
                          :href="item.href"
                          class="block max-w-40 truncate"
                        >
                          {{ item.title }}
                        </BreadcrumbLink>
                        <span v-else>{{ item.title }}</span>
                      </BreadcrumbItem>
                      <BreadcrumbSeparator
                        v-if="index < resolvedBreadcrumbs.length - 1"
                        class="hidden md:block"
                      />
                    </template>
                  </template>
                </BreadcrumbList>
              </Breadcrumb>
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
            <Button
              variant="ghost"
              size="icon"
              aria-label="Cari halaman"
              class="hidden size-8 rounded-full bg-muted transition-colors hover:bg-muted/80 md:inline-flex"
              @click="openSearch = true"
            >
              <Search class="size-4" />
            </Button>

            <CommandDialog v-model:open="openSearch">
              <CommandInput placeholder="Ketik pencarian..." />
              <CommandList>
                <CommandEmpty>Tidak ada hasil yang ditemukan.</CommandEmpty>
                <CommandGroup
                  v-for="group in searchGroups"
                  :key="group.heading"
                  :heading="group.heading"
                >
                  <CommandItem
                    v-for="item in group.items"
                    :key="item.url"
                    :value="`${group.heading} ${item.title}`"
                    @select="
                      () => {
                        router.push(item.url)
                        openSearch = false
                      }
                    "
                  >
                    {{ item.title }}
                  </CommandItem>
                </CommandGroup>
              </CommandList>
            </CommandDialog>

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
