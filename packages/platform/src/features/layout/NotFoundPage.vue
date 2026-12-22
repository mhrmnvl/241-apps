<script setup lang="ts">
import { computed } from 'vue'
import { useRoute } from 'vue-router'
import { NotFoundView, useAuthStore } from '../auth'
import AppShellLayout from './AppShellLayout.vue'

const authStore = useAuthStore()
const isAuthenticated = computed(() => Boolean(authStore.user))

const route = useRoute()
const fallback = [
  { title: 'Error', href: '#' },
  { title: '404 Tidak Ditemukan', href: '#' },
]
</script>

<template>
  <AppShellLayout
    v-if="isAuthenticated"
    :breadcrumbs="route.meta.breadcrumbs ?? fallback"
  >
    <NotFoundView />
  </AppShellLayout>
  <NotFoundView v-else />
</template>
