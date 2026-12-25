<script setup lang="ts">
import {
  Breadcrumb,
  BreadcrumbItem,
  BreadcrumbLink,
  BreadcrumbList,
  BreadcrumbPage,
  BreadcrumbSeparator,
} from '@mts241alikhlash/ui/breadcrumb'
import type { BreadcrumbItemType } from '@mts241alikhlash/web-shared/types/breadcrumb.types'

defineProps<{ items: BreadcrumbItemType[] }>()
</script>

<template>
  <Breadcrumb class="min-w-0">
    <BreadcrumbList class="min-w-0 flex-nowrap">
      <template
        v-for="(item, index) in items"
        :key="index"
      >
        <BreadcrumbItem
          :class="{ 'hidden md:block': index < items.length - 1 }"
        >
          <BreadcrumbPage
            v-if="index === items.length - 1"
            class="block max-w-28 truncate sm:max-w-xs"
          >
            {{ item.title }}
          </BreadcrumbPage>
          <BreadcrumbLink
            v-else-if="item.href"
            :href="item.href"
            class="block max-w-40 truncate"
          >
            {{ item.title }}
          </BreadcrumbLink>
          <span v-else>{{ item.title }}</span>
        </BreadcrumbItem>
        <BreadcrumbSeparator
          v-if="index < items.length - 1"
          class="hidden md:block"
        />
      </template>
    </BreadcrumbList>
  </Breadcrumb>
</template>
