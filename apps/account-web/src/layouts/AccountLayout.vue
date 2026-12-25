<script setup lang="ts">
import { computed, ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { ArrowLeft } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from '@mts241alikhlash/ui/dialog'
import { NavUser } from '@mts241alikhlash/ui'
import { SidebarProvider } from '@mts241alikhlash/ui/sidebar'
import { TooltipProvider } from '@mts241alikhlash/ui/tooltip'
import { ChangePasswordSection } from '@mts241alikhlash/platform/profile'
import {
  authService,
  useAuthStore,
  useSsoApps,
} from '@mts241alikhlash/platform/auth'

const route = useRoute()
const router = useRouter()
const store = useAuthStore()
const { apps, load } = useSsoApps()
void load()

const isPasswordDialogOpen = ref(false)

const backTo = computed(() =>
  apps.value.find((app) => app.key === route.query.from),
)

const userData = computed(() => ({
  name: store.user?.name?.trim() || store.user?.username || 'Pengguna',
  email: store.user?.username ?? '',
  avatar: '',
}))

function openPasswordDialog() {
  isPasswordDialogOpen.value = true
}

function handleViewProfile() {
  void router.push({ name: 'profile-view' })
}

async function handleLogout() {
  await authService.logoutUser()
  window.location.assign('/login')
}
</script>

<template>
  <SidebarProvider class="h-svh bg-muted/40">
    <div
      class="relative isolate flex h-svh w-full min-w-0 flex-col overflow-hidden"
    >
      <header
        data-app-topbar
        class="flex h-14 w-full shrink-0 items-center gap-2 border-b bg-card px-4 sm:px-6"
      >
        <RouterLink
          to="/"
          class="flex items-center gap-2 rounded-md px-1.5 py-1 font-semibold tracking-tight"
        >
          <img
            src="/logo.webp"
            alt=""
            class="size-6 object-contain"
          />
          <span class="text-control">241 Apps</span>
        </RouterLink>

        <template v-if="backTo">
          <span
            class="mx-1 h-4 w-px bg-border"
            aria-hidden="true"
          />
          <Button
            as-child
            variant="ghost"
            size="sm"
            class="min-w-0 text-muted-foreground hover:text-foreground"
          >
            <a
              :href="backTo.url"
              :aria-label="`Kembali ke ${backTo.label}`"
            >
              <ArrowLeft class="size-4" />
              <span class="hidden truncate sm:inline">
                Kembali ke {{ backTo.label }}
              </span>
            </a>
          </Button>
        </template>

        <div class="ml-auto flex shrink-0 items-center gap-2">
          <NavUser
            compact
            :user="userData"
            @view-profile="handleViewProfile"
            @change-password="openPasswordDialog"
            @logout="handleLogout"
          />
        </div>
      </header>

      <TooltipProvider :delay-duration="100">
        <main
          data-app-scroll
          class="flex min-h-0 min-w-0 flex-1 flex-col overflow-hidden p-4"
        >
          <slot><RouterView /></slot>
        </main>
      </TooltipProvider>
    </div>
  </SidebarProvider>

  <Dialog v-model:open="isPasswordDialogOpen">
    <DialogContent class="max-h-[calc(100dvh-2rem)] overflow-y-auto">
      <DialogHeader>
        <DialogTitle>Ganti Kata Sandi</DialogTitle>
        <DialogDescription>
          Masukkan kata sandi saat ini dan kata sandi baru untuk akun Anda.
        </DialogDescription>
      </DialogHeader>

      <ChangePasswordSection v-if="isPasswordDialogOpen" />
    </DialogContent>
  </Dialog>
</template>
