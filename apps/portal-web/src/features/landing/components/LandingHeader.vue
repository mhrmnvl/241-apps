<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import { RouterLink } from 'vue-router'
import type { PublicNavItem, PublicSchoolProfile } from '../types'
import { ADMISSION_URL, normalizePublicHref } from '../utils/publicLinks'
import LandingMenuModal from './LandingMenuModal.vue'
import LandingSearchModal from './LandingSearchModal.vue'

const props = withDefaults(
  defineProps<{
    navItems?: PublicNavItem[]
    profile?: PublicSchoolProfile | null
  }>(),
  {
    navItems: () => [],
    profile: null,
  },
)

const isSearchOpen = ref(false)
const isMenuOpen = ref(false)

const DEFAULT_TOP_NAV: PublicNavItem[] = [
  { id: 'home', label: 'Beranda', href: '/', isExternal: false },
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

const topNav = computed(() => {
  const source = props.navItems.length > 0 ? props.navItems : DEFAULT_TOP_NAV
  return source.slice(0, 5).map((item) => ({
    ...item,
    href: normalizePublicHref(item.href, item.isExternal),
  }))
})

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
          width="40"
          height="40"
          class="brand-logo"
        />
        <span class="brand-text">
          <span class="brand-name">{{ schoolName }}</span>
          <span class="brand-sub">Situs Resmi Madrasah</span>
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
            active-class="desktop-nav-link--active"
          >
            {{ item.label }}
          </RouterLink>
        </template>
      </nav>

      <div class="header-actions">
        <button
          type="button"
          class="header-action-btn"
          aria-label="Cari cepat"
          @click="openSearch"
        >
          <svg
            width="16"
            height="16"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="2"
            stroke-linecap="round"
            stroke-linejoin="round"
            aria-hidden="true"
          >
            <circle
              cx="11"
              cy="11"
              r="8"
            />
            <path d="m21 21-4.3-4.3" />
          </svg>
          <span class="search-label-short">Cari</span>
          <span class="search-label-full">Cari cepat</span>
        </button>

        <button
          type="button"
          class="header-action-btn"
          aria-haspopup="dialog"
          :aria-expanded="isMenuOpen"
          @click="openMenu"
        >
          <svg
            width="16"
            height="16"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="2"
            stroke-linecap="round"
            aria-hidden="true"
          >
            <path d="M4 7h16M4 12h16M4 17h16" />
          </svg>
          <span>Menu</span>
        </button>

        <a
          :href="ADMISSION_URL"
          target="_blank"
          rel="noopener noreferrer"
          class="header-ppdb-btn"
        >
          Daftar PPDB
        </a>
      </div>
    </div>

    <LandingSearchModal
      :open="isSearchOpen"
      :profile="profile"
      @close="isSearchOpen = false"
    />

    <LandingMenuModal
      :open="isMenuOpen"
      :nav-items="navItems"
      :identity="profile?.identity ?? null"
      @close="isMenuOpen = false"
    />
  </header>
</template>
