<script setup lang="ts">
import { Menu, X } from '@lucide/vue'
import { computed, ref } from 'vue'
import { RouterLink } from 'vue-router'

const props = withDefaults(
  defineProps<{
    ready?: boolean
    showInfo?: boolean
    showDownloads?: boolean
    showStories?: boolean
  }>(),
  { ready: true, showInfo: false, showDownloads: false, showStories: true },
)

const menuOpen = ref(false)

const navItems = computed(() => [
  { label: 'Mengenal', id: 'kehidupan' },
  { label: 'Gelombang', id: 'gelombang' },
  ...(props.showInfo ? [{ label: 'Informasi PPDB', id: 'informasi' }] : []),
  { label: 'Alur Daftar', id: 'alur' },
  { label: 'Persyaratan', id: 'persyaratan' },
  ...(props.showDownloads ? [{ label: 'Unduhan', id: 'unduhan' }] : []),
  ...(props.showStories ? [{ label: 'Cerita', id: 'cerita' }] : []),
  { label: 'FAQ', id: 'faq' },
])

function closeMenu(): void {
  menuOpen.value = false
}
</script>

<template>
  <header
    class="sticky top-0 z-30 border-b border-[#203f73]/15 bg-[#f5f2e9]/95 backdrop-blur"
  >
    <div
      class="mx-auto grid h-14 max-w-7xl grid-cols-[1fr_auto_1fr] items-center px-4 sm:px-6 lg:grid-cols-[auto_1fr_auto] lg:px-8"
    >
      <button
        type="button"
        class="inline-flex size-11 items-center justify-center justify-self-start rounded-lg text-[#203f73] lg:hidden"
        :aria-expanded="menuOpen"
        aria-label="Buka menu navigasi"
        @click="menuOpen = !menuOpen"
      >
        <X
          v-if="menuOpen"
          class="size-5"
          aria-hidden="true"
        />
        <Menu
          v-else
          class="size-5"
          aria-hidden="true"
        />
      </button>

      <RouterLink
        to="/"
        class="col-start-2 row-start-1 flex h-11 items-center justify-center rounded-lg px-1 lg:col-start-1 lg:justify-self-start"
        aria-label="PPDB 241, kembali ke halaman utama"
        @click="closeMenu"
      >
        <picture>
          <source
            media="(min-width: 640px)"
            srcset="/logo-name.webp"
          />
          <img
            src="/logo.webp"
            alt="Logo MTs Persis 241 Al-Ikhlash"
            class="h-9 w-auto object-contain"
          />
        </picture>
      </RouterLink>

      <nav
        v-if="ready"
        aria-label="Navigasi utama"
        class="hidden items-center justify-center gap-4 lg:flex"
      >
        <a
          v-for="item in navItems"
          :key="item.id"
          :href="`#${item.id}`"
          class="inline-flex min-h-11 items-center border-b-2 border-transparent px-2 text-sm font-semibold text-[#203f73] hover:border-[#836d29]"
        >
          {{ item.label }}
        </a>
      </nav>

      <RouterLink
        to="/login"
        class="col-start-3 row-start-1 inline-flex min-h-11 items-center justify-center justify-self-end border-b-2 border-transparent px-2 text-sm font-semibold text-[#203f73] hover:border-[#836d29]"
        aria-label="Masuk atau daftar"
        @click="closeMenu"
      >
        <span class="sm:hidden">Masuk</span>
        <span class="hidden sm:inline">Masuk / Daftar</span>
      </RouterLink>
    </div>

    <nav
      v-if="menuOpen && ready"
      aria-label="Navigasi seluler"
      class="border-t border-[#203f73]/15 bg-[#f5f2e9] px-4 py-3 lg:hidden"
    >
      <ul class="grid gap-1">
        <li
          v-for="item in navItems"
          :key="item.id"
        >
          <a
            :href="`#${item.id}`"
            class="flex min-h-11 items-center rounded-lg px-3 text-sm font-semibold text-[#203f73] hover:bg-[#efe9d8]"
            @click="closeMenu"
          >
            {{ item.label }}
          </a>
        </li>
      </ul>
    </nav>
  </header>
</template>
