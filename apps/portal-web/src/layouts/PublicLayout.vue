<script setup lang="ts">
import { computed } from 'vue'
import { RouterView, useRoute } from 'vue-router'
import {
  LandingFooter,
  LandingHeader,
  usePublicSchoolProfileQuery,
} from '@/features/landing'
import '@/features/landing/styles/landing.css'
import { usePublicNavigationQuery } from '@/features/page'

const route = useRoute()
const navQuery = usePublicNavigationQuery()
const profileQuery = usePublicSchoolProfileQuery()

const isFullBleed = computed(() => Boolean(route.meta.fullBleed))
const publicNav = computed(() => navQuery.data.value ?? [])
const profile = computed(() => profileQuery.data.value ?? null)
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
    />

    <main
      id="main-content"
      :class="
        isFullBleed ? 'flex-1' : 'mx-auto w-full max-w-5xl flex-1 px-4 py-6'
      "
    >
      <RouterView />
    </main>

    <LandingFooter
      :nav-items="publicNav"
      :identity="profile?.identity ?? null"
    />
  </div>
</template>
