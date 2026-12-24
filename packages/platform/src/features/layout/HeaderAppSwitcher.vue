<script setup lang="ts">
import { computed, onMounted } from 'vue'
import { AppSwitcher } from '@mts241alikhlash/ui'
import { authConfig, useSsoApps } from '../auth'

interface SwitcherApp {
  key: string
  name: string
  logo: string
}

const LOGO = '/logo.webp'

const { apps, load } = useSsoApps()
const current = computed<SwitcherApp>(() => ({
  key: authConfig.value.ssoApp,
  name: authConfig.value.appTitle,
  logo: authConfig.value.logoSrc,
}))
const currentKey = computed(() => current.value.key)

const items = computed<SwitcherApp[]>(() => {
  const listed = apps.value.map((app) => ({
    key: app.key,
    name: app.label,
    logo: app.key === currentKey.value ? current.value.logo : LOGO,
  }))
  return listed.some((app) => app.key === currentKey.value)
    ? listed
    : [current.value, ...listed]
})

function open(app: SwitcherApp) {
  if (app.key === currentKey.value) return
  const target = apps.value.find((candidate) => candidate.key === app.key)
  if (target) window.location.assign(target.url)
}

onMounted(() => {
  void load()
})
</script>

<template>
  <AppSwitcher
    :apps="items"
    :current-key="currentKey"
    @select="open"
  />
</template>
