<script setup lang="ts">
import { ChevronRight, Search, X } from '@lucide/vue'
import { ssoService } from '@mts241alikhlash/platform/auth'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Dialog,
  DialogClose,
  DialogContent,
  DialogHeader,
  DialogTitle,
} from '@mts241alikhlash/ui/dialog'
import { computed, nextTick, ref } from 'vue'
import { RouterLink } from 'vue-router'
import type { PublicNavItem, SchoolIdentitySnapshot } from '../types'
import { ADMISSION_URL, normalizePublicHref } from '../utils/publicLinks'
import ComfortChoices from './ComfortChoices.vue'

const props = defineProps<{
  open: boolean
  navItems: PublicNavItem[]
  identity: SchoolIdentitySnapshot | null
}>()

const emit = defineEmits<{
  close: []
  search: []
}>()

const menuLinks = computed(() =>
  props.navItems.map((item) => ({
    ...item,
    href: normalizePublicHref(item.href, item.isExternal),
  })),
)

const isSearchNext = ref(false)

function closeMenu() {
  emit('close')
}

function chooseSearch() {
  isSearchNext.value = true
  closeMenu()
}

async function openNext() {
  if (!isSearchNext.value) return
  isSearchNext.value = false
  await nextTick()
  emit('search')
}
</script>

<template>
  <Dialog
    :open="open"
    @update:open="closeMenu"
  >
    <DialogContent
      size="xl"
      class="marker-menu"
      :aria-describedby="undefined"
      :show-close-button="false"
      @close-auto-focus="openNext"
    >
      <DialogHeader standard>
        <div class="menu-brand">
          <img
            src="/logo.webp"
            alt=""
            width="40"
            height="40"
          />
          <span class="menu-brand-full">{{
            identity?.name ?? 'MTs Persis 241'
          }}</span>
          <span class="brand-name-short">MTs Persis 241</span>
        </div>
        <DialogTitle>Menu</DialogTitle>
        <DialogClose as-child>
          <Button
            class="menu-close marker-icon"
            variant="outline"
            size="icon"
            type="button"
            aria-label="Tutup menu"
          >
            <X aria-hidden="true" />
          </Button>
        </DialogClose>
      </DialogHeader>

      <div class="menu-sheet-body">
        <nav aria-label="Navigasi utama">
          <ul
            class="menu-link-list marker-panel marker-panel--white marker-frame"
          >
            <li
              v-for="item in menuLinks"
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
                <ChevronRight aria-hidden="true" />
              </a>
              <RouterLink
                v-else
                :to="item.href"
                class="menu-nav-link"
                @click="closeMenu"
              >
                {{ item.label }}
                <ChevronRight aria-hidden="true" />
              </RouterLink>
            </li>
          </ul>
        </nav>
        <div class="menu-action-banner">
          <Button
            as="a"
            :href="ADMISSION_URL"
            target="_blank"
            rel="noopener noreferrer"
            @click="closeMenu"
          >
            Daftar PPDB
          </Button>
          <Button
            type="button"
            variant="outline"
            @click="chooseSearch"
          >
            <Search aria-hidden="true" />
            Cari
          </Button>
          <Button
            v-if="!menuLinks.some(({ href }) => href === '/explore')"
            as-child
            variant="link"
          >
            <RouterLink
              to="/explore"
              @click="closeMenu"
              >Ruang jelajah</RouterLink
            >
          </Button>
          <Button
            as="a"
            variant="link"
            :href="ssoService.accountsUrl('/')"
            @click="closeMenu"
          >
            Masuk Portal Staf (Akun)
          </Button>
        </div>
        <section aria-labelledby="menu-comfort-title">
          <h3
            id="menu-comfort-title"
            class="menu-comfort-title"
          >
            Kenyamanan membaca
          </h3>
          <ComfortChoices @read="closeMenu" />
        </section>
      </div>
    </DialogContent>
  </Dialog>
</template>
