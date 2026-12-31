<script setup lang="ts">
import { ssoService } from '@mts241alikhlash/platform/auth'
import { currentYearWib } from '@mts241alikhlash/web-shared/utils/format'
import { computed } from 'vue'
import { RouterLink } from 'vue-router'
import { SITE_PAGES } from '../data/landingSections'
import type { PublicNavItem, SchoolIdentitySnapshot } from '../types'
import {
  ADMISSION_URL,
  formatIdentityAddress,
  normalizePublicHref,
} from '../utils/publicLinks'
import { schoolNameLines } from '../utils/unbroken'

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
const details = computed(() => {
  const { nsm, npsn, phone, email } = props.identity ?? {}
  return [
    { label: 'NSM', text: nsm },
    { label: 'NPSN', text: npsn },
    { label: 'Alamat', text: formatIdentityAddress(props.identity) },
    { label: 'Telepon', text: phone, href: `tel:${phone}` },
    { label: 'Surel', text: email, href: `mailto:${email}` },
  ].filter(({ text }) => text)
})

const defaultNav = [
  { label: 'Beranda', to: '/' },
  ...SITE_PAGES.map(({ label, href }) => ({ label, to: href })),
  { label: 'Berita', to: '/news' },
  { label: 'Artikel', to: '/articles' },
  { label: 'Pengumuman', to: '/announcements' },
  { label: 'Agenda', to: '/agenda' },
  { label: 'Galeri', to: '/gallery' },
  { label: 'Ruang jelajah', to: '/explore' },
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
            <span class="footer-plate">
              <img
                src="/logo.webp"
                alt="Logo MTs Persis 241 Al-Ikhlash"
                width="40"
                height="40"
                loading="lazy"
                class="footer-logo"
              />
            </span>
            <p class="footer-brand-name">
              {{
                schoolNameLines(identity?.name ?? 'MTs Persis 241 Al-Ikhlash')
              }}
            </p>
          </div>
          <dl
            v-if="details.length"
            class="footer-details"
          >
            <div
              v-for="{ label, text, href } in details"
              :key="label"
            >
              <dt>{{ label }}</dt>
              <dd>
                <a
                  v-if="href"
                  class="footer-link"
                  :href="href"
                  >{{ text }}</a
                >
                <template v-else>{{ text }}</template>
              </dd>
            </div>
          </dl>
        </div>

        <nav
          aria-labelledby="footer-nav-heading"
          class="footer-col footer-pages"
        >
          <h2
            id="footer-nav-heading"
            class="footer-col-heading"
          >
            Halaman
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
          class="footer-col footer-services"
        >
          <h2
            id="footer-services-heading"
            class="footer-col-heading"
          >
            Layanan daring
          </h2>
          <ul class="footer-link-list">
            <li>
              <a
                :href="ADMISSION_URL"
                target="_blank"
                rel="noopener noreferrer"
                class="footer-link"
              >
                Daftar PPDB
              </a>
            </li>
            <li>
              <a
                :href="ssoService.accountsUrl('/')"
                class="footer-link"
              >
                Portal staf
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
