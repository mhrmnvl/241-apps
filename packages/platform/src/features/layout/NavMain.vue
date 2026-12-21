<script setup lang="ts">
import { RouterLink, useRoute } from 'vue-router'
import { computed } from 'vue'
import {
  Collapsible,
  CollapsibleContent,
  CollapsibleTrigger,
} from '@mts241alikhlash/ui/collapsible'
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuTrigger,
} from '@mts241alikhlash/ui/dropdown-menu'
import {
  SidebarGroup,
  SidebarGroupLabel,
  SidebarMenu,
  SidebarMenuButton,
  SidebarMenuItem,
  useSidebar,
} from '@mts241alikhlash/ui/sidebar'
import type {
  MenuItem,
  MenuSection,
  SubMenuItem,
} from '@mts241alikhlash/web-shared/types/menu.types'
import { ChevronRight } from '@lucide/vue'
import NavMainSubList from './NavMainSubList.vue'

const props = defineProps<{
  sections: MenuSection[]
}>()

const route = useRoute()
const { isMobile, setOpenMobile, state } = useSidebar()

const iconOnly = computed(() => state.value === 'collapsed' && !isMobile.value)

function handleLinkClick() {
  if (isMobile.value) {
    setOpenMobile(false)
  }
}

const activeItems = computed(() => {
  const set = new Set<string>()

  for (const section of props.sections) {
    for (const item of section.items) {
      const subs = item.items ?? []
      if (subs.some((sub) => isSubActive(sub, subs))) {
        set.add(item.title)
      }
    }
  }

  return set
})

function isItemActive(item: MenuItem): boolean {
  return activeItems.value.has(item.title)
}

function isSubActive(sub: SubMenuItem, siblings: SubMenuItem[]): boolean {
  if (sub.items?.length) {
    return sub.items.some((child) => isSubActive(child, sub.items!))
  }
  if (sub.url === '#') return false
  const path = route.path

  const hasBetterSiblingMatch = siblings.some((sibling) => {
    if (sibling.url === sub.url || sibling.url === '#') return false
    return sibling.url.length > sub.url.length && path.startsWith(sibling.url)
  })

  if (hasBetterSiblingMatch) return false

  return path === sub.url || path.startsWith(sub.url + '/')
}

function flattenSubItems(subs: SubMenuItem[]): SubMenuItem[] {
  return subs.flatMap((sub) =>
    sub.items?.length ? flattenSubItems(sub.items) : [sub],
  )
}
</script>

<template>
  <SidebarGroup
    v-for="section in sections"
    :key="section.label"
  >
    <SidebarGroupLabel>{{ section.label }}</SidebarGroupLabel>
    <SidebarMenu>
      <template
        v-for="item in section.items"
        :key="item.title"
      >
        <SidebarMenuItem v-if="!item.items?.length">
          <SidebarMenuButton
            as-child
            :tooltip="item.title"
            :is-active="route.path === item.url"
          >
            <RouterLink
              :to="item.url"
              @click="handleLinkClick"
            >
              <component :is="item.icon" />
              <span
                class="min-w-0 truncate"
                :title="item.title"
                >{{ item.title }}</span
              >
            </RouterLink>
          </SidebarMenuButton>
        </SidebarMenuItem>

        <SidebarMenuItem v-else-if="iconOnly">
          <DropdownMenu>
            <DropdownMenuTrigger as-child>
              <SidebarMenuButton
                :tooltip="item.title"
                :is-active="isItemActive(item)"
                :aria-label="item.title"
              >
                <component :is="item.icon" />
                <span
                  class="min-w-0 truncate"
                  :title="item.title"
                  >{{ item.title }}</span
                >
              </SidebarMenuButton>
            </DropdownMenuTrigger>
            <DropdownMenuContent
              side="right"
              align="start"
              class="min-w-48"
            >
              <DropdownMenuLabel>{{ item.title }}</DropdownMenuLabel>
              <DropdownMenuItem
                v-for="subItem in flattenSubItems(item.items ?? [])"
                :key="subItem.key ?? subItem.title"
                as-child
              >
                <RouterLink
                  :to="subItem.url"
                  :aria-current="
                    isSubActive(subItem, flattenSubItems(item.items ?? []))
                      ? 'page'
                      : undefined
                  "
                  @click="handleLinkClick"
                >
                  {{ subItem.title }}
                </RouterLink>
              </DropdownMenuItem>
            </DropdownMenuContent>
          </DropdownMenu>
        </SidebarMenuItem>

        <Collapsible
          v-else
          as-child
          :default-open="isItemActive(item)"
          class="group/collapsible"
        >
          <SidebarMenuItem>
            <CollapsibleTrigger as-child>
              <SidebarMenuButton
                :tooltip="item.title"
                :is-active="isItemActive(item)"
              >
                <component :is="item.icon" />
                <span
                  class="min-w-0 truncate"
                  :title="item.title"
                  >{{ item.title }}</span
                >
                <ChevronRight
                  class="ml-auto shrink-0 transition-transform duration-200 group-data-[state=open]/collapsible:rotate-90"
                />
              </SidebarMenuButton>
            </CollapsibleTrigger>

            <CollapsibleContent>
              <NavMainSubList
                :items="item.items ?? []"
                :is-active="isSubActive"
                @navigate="handleLinkClick"
              />
            </CollapsibleContent>
          </SidebarMenuItem>
        </Collapsible>
      </template>
    </SidebarMenu>
  </SidebarGroup>
</template>
