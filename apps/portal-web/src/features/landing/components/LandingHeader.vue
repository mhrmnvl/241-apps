<script setup lang="ts">
import { Menu, Search } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import { RouterLink } from 'vue-router'
import { providePageReader } from '../composables/usePageReader'
import type { PublicNavItem, PublicSchoolProfile } from '../types'
import { ADMISSION_URL, normalizePublicHref } from '../utils/publicLinks'
import LandingMenuModal from './LandingMenuModal.vue'
import LandingPill from './LandingPill.vue'
import LandingSearchModal from './LandingSearchModal.vue'

const props = withDefaults(
  defineProps<{
    navItems?: PublicNavItem[]
    profile?: PublicSchoolProfile | null
    hasPill?: boolean
  }>(),
  {
    navItems: () => [],
    profile: null,
  },
)

providePageReader()

const isSearchOpen = ref(false)
const isMenuOpen = ref(false)

const DEFAULT_TOP_NAV: PublicNavItem[] = [
  { id: 'about', label: 'Profil', href: '/about', isExternal: false },
  { id: 'students', label: 'Siswa', href: '/students', isExternal: false },
  { id: 'services', label: 'Layanan', href: '/services', isExternal: false },
  { id: 'news', label: 'Berita', href: '/news', isExternal: false },
  {
    id: 'announcements',
    label: 'Pengumuman',
    href: '/announcements',
    isExternal: false,
  },
  { id: 'agenda', label: 'Agenda', href: '/agenda', isExternal: false },
  { id: 'gallery', label: 'Galeri', href: '/gallery', isExternal: false },
]

const navigation = computed(() => {
  const source = props.navItems.length > 0 ? props.navItems : DEFAULT_TOP_NAV
  return source.map((item) => ({
    ...item,
    href: normalizePublicHref(item.href, item.isExternal),
  }))
})

const topNav = computed(() => navigation.value.slice(0, 7))

const schoolName = computed(
  () => props.profile?.identity?.name ?? 'MTs Persis 241 Al-Ikhlash',
)

function openSearch() {
  isMenuOpen.value = false
  isSearchOpen.value = true
}

function openMenu() {
  isSearchOpen.value = false
  isMenuOpen.value = true
}

function handleShortcut(event: KeyboardEvent) {
  if ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === 'k') {
    event.preventDefault()
    openSearch()
  }
}

onMounted(() => {
  if (typeof window !== 'undefined') {
    window.addEventListener('keydown', handleShortcut)
  }
})

onBeforeUnmount(() => {
  if (typeof window !== 'undefined') {
    window.removeEventListener('keydown', handleShortcut)
  }
})
</script>

<template>
  <header class="landing-header">
    <div class="landing-header-inner">
      <RouterLink
        to="/"
        class="brand-link"
      >
        <img
          src="/logo.webp"
          alt="Logo MTs Persis 241 Al-Ikhlash"
          width="32"
          height="32"
          class="brand-logo"
        />
        <span class="brand-text">
          <span class="brand-name">{{ schoolName }}</span>
          <span class="brand-name-short">MTs Persis 241</span>
        </span>
      </RouterLink>

      <nav
        class="desktop-nav"
        aria-label="Navigasi utama"
      >
        <template
          v-for="item in topNav"
          :key="item.id"
        >
          <a
            v-if="item.isExternal"
            :href="item.href"
            target="_blank"
            rel="noopener noreferrer"
            class="desktop-nav-link"
          >
            {{ item.label }}
          </a>
          <RouterLink
            v-else
            :to="item.href"
            class="desktop-nav-link"
            :active-class="item.href === '/' ? '' : 'desktop-nav-link--active'"
            exact-active-class="desktop-nav-link--active"
          >
            {{ item.label }}
          </RouterLink>
        </template>
      </nav>

      <div class="header-actions">
        <Button
          type="button"
          variant="outline"
          size="icon"
          class="marker-icon"
          aria-label="Cari cepat"
          @click="openSearch"
        >
          <Search aria-hidden="true" />
        </Button>

        <Button
          type="button"
          variant="outline"
          size="icon"
          class="marker-icon"
          aria-label="Menu"
          aria-haspopup="dialog"
          :aria-expanded="isMenuOpen"
          @click="openMenu"
        >
          <Menu aria-hidden="true" />
        </Button>

        <Button
          as="a"
          class="hidden sm:inline-flex"
          :href="ADMISSION_URL"
          target="_blank"
          rel="noopener noreferrer"
        >
          Daftar PPDB
        </Button>
        <slot name="tools" />
      </div>
    </div>

    <LandingPill
      v-if="hasPill"
      @menu="openMenu"
    />

    <LandingSearchModal
      :open="isSearchOpen"
      :profile="profile"
      @close="isSearchOpen = false"
    />

    <LandingMenuModal
      :open="isMenuOpen"
      :nav-items="navigation"
      :identity="profile?.identity ?? null"
      @close="isMenuOpen = false"
      @search="openSearch"
    />
  </header>
</template>
