<script setup lang="ts">
import { LABEL_ABOVE_KEY } from '@mts241alikhlash/ui/form'
import { computed, provide } from 'vue'
import { RouterView, useRoute } from 'vue-router'
import {
  LandingComfortPanel,
  LandingFooter,
  LandingHeader,
  LanternNotice,
  useComfort,
  usePublicSchoolProfileQuery,
} from '@/features/landing'
import '@/features/landing/styles/landing.css'
import { usePublicNavigationQuery } from '@/features/page'
import { useServedSections } from '@/features/landing/composables/useServedSections'
import { isSectionLinkAvailable } from '@/features/landing/utils/sectionAvailability'
import {
  REACHABLE_LANTERNS,
  useReachableLanterns,
} from '@/features/landing/composables/useReachableLanterns'

provide(LABEL_ABOVE_KEY, true)
useComfort()

const route = useRoute()
const navQuery = usePublicNavigationQuery()
const profileQuery = usePublicSchoolProfileQuery()
provide(REACHABLE_LANTERNS, useReachableLanterns())

const isBrochure = computed(() => route.name === 'public-brochure')
const isFullBleed = computed(() => Boolean(route.meta.fullBleed))
const profile = computed(() => profileQuery.data.value ?? null)
const { filledParts } = useServedSections(() =>
  (navQuery.data.value ?? []).some(
    ({ href, isExternal }) => !isExternal && href.includes('#'),
  ),
)
const publicNav = computed(() =>
  (navQuery.data.value ?? []).filter(
    ({ href, isExternal }) =>
      isExternal ||
      isSectionLinkAvailable(href, profile.value, filledParts.value),
  ),
)
</script>

<template>
  <div class="landing-page-shell flex min-h-svh flex-col">
    <a
      href="#main-content"
      class="landing-skip-link"
    >
      Langsung ke isi halaman
    </a>

    <LandingHeader
      :nav-items="publicNav"
      :profile="profile"
      :has-pill="!isBrochure"
    />

    <LandingComfortPanel v-if="!isBrochure" />

    <main
      id="main-content"
      :class="['flex-1', { 'public-page': !isFullBleed }]"
    >
      <RouterView />
    </main>

    <LandingFooter
      :nav-items="publicNav"
      :identity="profile?.identity ?? null"
    />

    <LanternNotice />
  </div>
</template>
