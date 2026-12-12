<script setup lang="ts">
import { AppLayout } from '@mts241alikhlash/platform/layout'
import type { BreadcrumbItemType } from '@mts241alikhlash/web-shared/types/breadcrumb.types'
import { effectivePermissions } from '@/app/providers/router/homeRoute'
import HeaderAppSwitcher from '@/components/layout/HeaderAppSwitcher.vue'
import { admissionMenuSections } from '@/config/menuConfig'

defineProps<{ breadcrumbs?: BreadcrumbItemType[] }>()
</script>

<template>
  <AppLayout
    :menu-sections="admissionMenuSections"
    :breadcrumbs="breadcrumbs"
    :permissions-for="effectivePermissions"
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
    <slot>
      <router-view />
    </slot>
  </AppLayout>
</template>
