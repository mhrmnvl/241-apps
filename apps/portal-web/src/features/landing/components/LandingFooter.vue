<script setup lang="ts">
import { currentYearWib } from '@mts241alikhlash/web-shared/utils/format'
import { computed } from 'vue'
import { RouterLink } from 'vue-router'
import { ssoService } from '@mts241alikhlash/platform/auth'
import type { PublicNavItem, SchoolIdentitySnapshot } from '../types'
import {
  ADMISSION_URL,
  formatIdentityAddress,
  normalizePublicHref,
} from '../utils/publicLinks'

const props = withDefaults(
  defineProps<{
    navItems?: PublicNavItem[]
    identity?: SchoolIdentitySnapshot | null
  }>(),
  {
    navItems: () => [],
    identity: null,
  },
)

const currentYear = currentYearWib()
const addressText = computed(() => formatIdentityAddress(props.identity))

const defaultNav = [
  { label: 'Beranda', to: '/' },
  { label: 'Berita', to: '/news' },
  { label: 'Artikel', to: '/articles' },
  { label: 'Pengumuman', to: '/announcements' },
  { label: 'Agenda', to: '/agenda' },
  { label: 'Galeri', to: '/gallery' },
]

const defaultHrefSet = new Set(defaultNav.map((item) => item.to))

const extraNav = computed(() =>
  props.navItems
    .map((item) => ({
      ...item,
      href: normalizePublicHref(item.href, item.isExternal),
    }))
    .filter((item) => item.isExternal || !defaultHrefSet.has(item.href)),
)
</script>

<template>
  <footer class="landing-footer">
    <div class="footer-inner">
      <div class="footer-grid">
        <div class="footer-brand-col">
          <div class="footer-brand-head">
            <img
              src="/logo.webp"
              alt="Logo MTs Persis 241 Al-Ikhlash"
              width="40"
              height="40"
              loading="lazy"
              class="footer-logo"
            />
            <div>
              <p class="footer-brand-name">
                {{ identity?.name ?? 'MTs Persis 241 Al-Ikhlash' }}
              </p>
              <p
                v-if="identity?.nsm || identity?.npsn"
                class="footer-brand-ids"
              >
                <span v-if="identity?.nsm">NSM {{ identity.nsm }}</span>
                <span v-if="identity?.nsm && identity?.npsn"> · </span>
                <span v-if="identity?.npsn">NPSN {{ identity.npsn }}</span>
              </p>
            </div>
          </div>
          <p
            v-if="addressText"
            class="footer-address"
          >
            {{ addressText }}
          </p>
          <p
            v-if="identity?.phone || identity?.email"
            class="footer-contact-meta"
          >
            <span v-if="identity?.phone">{{ identity.phone }}</span>
            <span v-if="identity?.phone && identity?.email"> · </span>
            <span v-if="identity?.email">{{ identity.email }}</span>
          </p>
        </div>

        <nav
          aria-labelledby="footer-nav-heading"
          class="footer-col"
        >
          <h2
            id="footer-nav-heading"
            class="footer-col-heading"
          >
            Navigasi Halaman
          </h2>
          <ul class="footer-link-list">
            <li
              v-for="item in defaultNav"
              :key="item.to"
            >
              <RouterLink
                :to="item.to"
                class="footer-link"
              >
                {{ item.label }}
              </RouterLink>
            </li>
            <li
              v-for="item in extraNav"
              :key="item.id"
            >
              <a
                v-if="item.isExternal"
                :href="item.href"
                target="_blank"
                rel="noopener noreferrer"
                class="footer-link"
              >
                {{ item.label }}
              </a>
              <RouterLink
                v-else
                :to="item.href"
                class="footer-link"
              >
                {{ item.label }}
              </RouterLink>
            </li>
          </ul>
        </nav>

        <nav
          aria-labelledby="footer-services-heading"
          class="footer-col"
        >
          <h2
            id="footer-services-heading"
            class="footer-col-heading"
          >
            Layanan 241 Apps
          </h2>
          <ul class="footer-link-list">
            <li>
              <a
                :href="ADMISSION_URL"
                target="_blank"
                rel="noopener noreferrer"
                class="footer-link"
              >
                Penerimaan Siswa Baru (PPDB)
              </a>
            </li>
            <li>
              <a
                :href="ssoService.accountsUrl('/')"
                class="footer-link"
              >
                Portal Staf (Akun)
              </a>
            </li>
          </ul>
        </nav>
      </div>

      <p class="footer-copyright">
        &copy; {{ currentYear }} MTs Persis 241 Al-Ikhlash
      </p>
    </div>
  </footer>
</template>
