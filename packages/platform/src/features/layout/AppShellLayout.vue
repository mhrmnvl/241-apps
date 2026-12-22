<script setup lang="ts">
import { computed } from 'vue'
import type { BreadcrumbItemType } from '@mts241alikhlash/web-shared/types/breadcrumb.types'
import AppLayout from './AppLayout.vue'
import HeaderAppSwitcher from './HeaderAppSwitcher.vue'
import { useAppShell } from './appShell'

defineProps<{ breadcrumbs?: BreadcrumbItemType[] }>()

const { name, logo, menuSections, permissionsFor } = useAppShell()

const sections =
  typeof menuSections === 'function'
    ? menuSections()
    : computed(() => menuSections)
</script>

<template>
  <AppLayout
    :menu-sections="sections"
    :breadcrumbs="breadcrumbs"
    :permissions-for="permissionsFor"
  >
    <template #app-switcher>
      <HeaderAppSwitcher
        :name="name"
        :logo="logo"
      />
    </template>
    <template
      v-if="$slots.breadcrumb"
      #breadcrumb
    >
      <slot name="breadcrumb" />
    </template>
    <slot><RouterView /></slot>
  </AppLayout>
</template>
