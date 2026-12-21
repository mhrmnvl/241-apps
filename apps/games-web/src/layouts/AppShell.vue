<script setup lang="ts">
import { BookOpen, Home } from '@lucide/vue'
import { useRoute } from 'vue-router'
import { Button } from '@mts241alikhlash/ui/button'

const route = useRoute()

function isActive(prefix: string): boolean {
  if (prefix === '/') return route.path === '/'
  return route.path.startsWith(prefix)
}
</script>

<template>
  <div class="min-h-screen bg-background text-foreground">
    <header
      class="sticky top-0 z-20 border-b border-border bg-background/95 backdrop-blur"
    >
      <div
        class="mx-auto flex max-w-6xl items-center justify-between gap-4 px-4 py-3"
      >
        <router-link
          to="/"
          class="flex items-center gap-2 font-semibold tracking-tight"
        >
          <img
            src="/logo.webp"
            alt="Logo MTs Persis 241 Al-Ikhlash"
            class="size-9 rounded-lg object-contain"
          />
          <span class="flex flex-col leading-tight">
            <span class="font-game text-base font-bold">241 Games</span>
            <span class="text-xs font-normal text-muted-foreground">
              MTs Persis 241 Al-Ikhlash
            </span>
          </span>
        </router-link>

        <nav class="flex items-center gap-2">
          <Button
            as-child
            :variant="isActive('/') ? 'default' : 'ghost'"
            size="sm"
          >
            <router-link to="/">
              <Home class="size-4" />
              Beranda
            </router-link>
          </Button>
          <Button
            as-child
            :variant="isActive('/bank-soal') ? 'default' : 'ghost'"
            size="sm"
          >
            <router-link to="/bank-soal">
              <BookOpen class="size-4" />
              Bank Soal
            </router-link>
          </Button>
        </nav>
      </div>
    </header>

    <main class="mx-auto max-w-6xl px-4 py-6">
      <router-view />
    </main>
  </div>
</template>
