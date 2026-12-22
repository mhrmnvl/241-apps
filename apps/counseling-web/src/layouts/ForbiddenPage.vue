<script setup lang="ts">
import { computed } from 'vue'
import { useRouter } from 'vue-router'
import { ShieldX } from '@lucide/vue'
import { useAuthStore } from '@mts241alikhlash/platform/auth'
import { AppShellLayout } from '@mts241alikhlash/platform/layout/shell'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { landingPath } from '@/app/providers/router'

const router = useRouter()
const authStore = useAuthStore()
const isAuthenticated = computed(() => Boolean(authStore.user))

const breadcrumbs = [
  { title: 'Error', href: '#' },
  { title: '403 Akses Ditolak', href: '#' },
]

function goHome() {
  const target = landingPath(authStore.user?.permissions ?? [])
  void router.push(target)
}
</script>

<template>
  <AppShellLayout
    v-if="isAuthenticated"
    :breadcrumbs="breadcrumbs"
  >
    <Card class="mx-auto max-w-md">
      <CardHeader standard>
        <CardTitle class="flex items-center gap-2">
          <ShieldX class="size-5 text-destructive" />
          Akses Ditolak
        </CardTitle>
      </CardHeader>
      <CardContent
        variant="standard"
        class="space-y-4"
      >
        <p class="text-sm text-muted-foreground">
          Anda tidak memiliki izin untuk membuka halaman ini.
        </p>
        <Button
          type="button"
          @click="goHome"
        >
          Kembali ke Beranda
        </Button>
      </CardContent>
    </Card>
  </AppShellLayout>
  <div
    v-else
    class="flex min-h-svh items-center justify-center p-4"
  >
    <Card class="w-full max-w-md">
      <CardHeader standard>
        <CardTitle class="flex items-center gap-2">
          <ShieldX class="size-5 text-destructive" />
          Akses Ditolak
        </CardTitle>
      </CardHeader>
      <CardContent
        variant="standard"
        class="space-y-4"
      >
        <p class="text-sm text-muted-foreground">
          Anda tidak memiliki izin untuk membuka halaman ini.
        </p>
        <Button
          type="button"
          @click="goHome"
        >
          Kembali ke Beranda
        </Button>
      </CardContent>
    </Card>
  </div>
</template>
