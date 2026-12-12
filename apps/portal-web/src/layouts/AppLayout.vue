<script setup lang="ts">
import { AppLayout } from '@mts241alikhlash/platform/layout'
import type { BreadcrumbItemType } from '@mts241alikhlash/web-shared/types/breadcrumb.types'
import { portalMenuSections } from '@/config/menuConfig'
import HeaderAppSwitcher from './HeaderAppSwitcher.vue'

defineProps<{ breadcrumbs?: BreadcrumbItemType[] }>()
</script>

<template>
  <AppLayout
    :menu-sections="portalMenuSections"
    :breadcrumbs="breadcrumbs"
  >
    <template #app-switcher>
      <HeaderAppSwitcher />
    </template>
    <template
      v-if="$slots.breadcrumb"
      #breadcrumb
    >
      <slot name="breadcrumb" />
    </template>
    <slot />
  </AppLayout>
</template>
