<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, ref, watch } from 'vue'
import { RouterLink } from 'vue-router'
import { ssoService } from '@mts241alikhlash/platform/auth'
import type { PublicNavItem, SchoolIdentitySnapshot } from '../types'
import { trapFocus } from '../utils/focusTrap'
import { ADMISSION_URL, normalizePublicHref } from '../utils/publicLinks'

const props = defineProps<{
  open: boolean
  navItems: PublicNavItem[]
  identity: SchoolIdentitySnapshot | null
}>()

const emit = defineEmits<{
  close: []
}>()

const dialogRef = ref<HTMLElement | null>(null)
const closeButtonRef = ref<HTMLButtonElement | null>(null)
let lastFocusedElement: HTMLElement | null = null

const normalizedCmsNav = computed(() =>
  props.navItems.map((item) => ({
    ...item,
    href: normalizePublicHref(item.href, item.isExternal),
  })),
)

const sectionLinks = [
  { label: 'Beranda', to: '/' },
  { label: 'Profil & Identitas Madrasah', to: '/#profil' },
  { label: 'Eksplorasi Kurikulum', to: '/#kurikulum' },
  { label: 'Kabar & Agenda Terbaru', to: '/#kabar' },
  { label: 'Lokasi & Kontak', to: '/#kontak' },
]

const portalListings = [
  { label: 'Berita Madrasah', to: '/news' },
  { label: 'Artikel Pendidikan', to: '/articles' },
  { label: 'Pengumuman Resmi', to: '/announcements' },
  { label: 'Agenda Kegiatan', to: '/agenda' },
  { label: 'Galeri Dokumentasi', to: '/gallery' },
]

function closeMenu() {
  emit('close')
}

function handleWindowKeydown(event: KeyboardEvent) {
  if (!props.open) return
  if (event.key === 'Escape') {
    event.preventDefault()
    closeMenu()
    return
  }
  if (event.key === 'Tab') {
    trapFocus(dialogRef.value, event)
  }
}

watch(
  () => props.open,
  async (isOpen) => {
    if (isOpen) {
      lastFocusedElement =
        document.activeElement instanceof HTMLElement
          ? document.activeElement
          : null
      if (typeof window !== 'undefined') {
        window.addEventListener('keydown', handleWindowKeydown)
      }
      await nextTick()
      closeButtonRef.value?.focus()
    } else {
      if (typeof window !== 'undefined') {
        window.removeEventListener('keydown', handleWindowKeydown)
      }
      await nextTick()
      lastFocusedElement?.focus()
      lastFocusedElement = null
    }
  },
  { immediate: true },
)

onBeforeUnmount(() => {
  if (typeof window !== 'undefined') {
    window.removeEventListener('keydown', handleWindowKeydown)
  }
})
</script>

<template>
  <div
    v-if="open"
    ref="dialogRef"
    class="menu-backdrop"
    role="dialog"
    aria-modal="true"
    aria-labelledby="landing-menu-title"
    @click.self="closeMenu"
    @keydown.escape.prevent="closeMenu"
  >
    <div class="menu-sheet">
      <div class="menu-sheet-head">
        <div>
          <p class="menu-sheet-kicker">Navigasi Situs</p>
          <h2
            id="landing-menu-title"
            class="menu-sheet-title"
          >
            {{ identity?.name ?? 'MTs Persis 241 Al-Ikhlash' }}
          </h2>
        </div>
        <button
          ref="closeButtonRef"
          type="button"
          class="menu-close-btn"
          aria-label="Tutup menu navigasi"
          @click="closeMenu"
        >
          Tutup
        </button>
      </div>

      <div class="menu-sheet-body">
        <div class="menu-action-banner">
          <a
            :href="ADMISSION_URL"
            target="_blank"
            rel="noopener noreferrer"
            class="menu-primary-cta"
            @click="closeMenu"
          >
            Daftar Santri Baru (PPDB)
          </a>
          <a
            :href="ssoService.accountsUrl('/')"
            class="menu-secondary-cta"
            @click="closeMenu"
          >
            Masuk Portal Staf (241 Akun)
          </a>
        </div>

        <div class="menu-columns">
          <nav aria-label="Bagian beranda">
            <p class="menu-col-heading">Jelajahi Profil</p>
            <ul class="menu-link-list">
              <li
                v-for="item in sectionLinks"
                :key="item.to"
              >
                <RouterLink
                  :to="item.to"
                  class="menu-nav-link"
                  @click="closeMenu"
                >
                  {{ item.label }}
                </RouterLink>
              </li>
            </ul>
          </nav>

          <nav aria-label="Kanal informasi">
            <p class="menu-col-heading">Publikasi &amp; Agenda</p>
            <ul class="menu-link-list">
              <li
                v-for="item in portalListings"
                :key="item.to"
              >
                <RouterLink
                  :to="item.to"
                  class="menu-nav-link"
                  @click="closeMenu"
                >
                  {{ item.label }}
                </RouterLink>
              </li>
            </ul>
          </nav>

          <nav
            v-if="normalizedCmsNav.length > 0"
            aria-label="Tautan pilihan madrasah"
          >
            <p class="menu-col-heading">Halaman Madrasah</p>
            <ul class="menu-link-list">
              <li
                v-for="item in normalizedCmsNav"
                :key="item.id"
              >
                <a
                  v-if="item.isExternal"
                  :href="item.href"
                  target="_blank"
                  rel="noopener noreferrer"
                  class="menu-nav-link"
                  @click="closeMenu"
                >
                  {{ item.label }}
                </a>
                <RouterLink
                  v-else
                  :to="item.href"
                  class="menu-nav-link"
                  @click="closeMenu"
                >
                  {{ item.label }}
                </RouterLink>
              </li>
            </ul>
          </nav>
        </div>
      </div>
    </div>
  </div>
</template>
