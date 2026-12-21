<script setup lang="ts">
import { RouterLink } from 'vue-router'
import { ChevronRight } from '@lucide/vue'
import {
  Collapsible,
  CollapsibleContent,
  CollapsibleTrigger,
} from '@mts241alikhlash/ui/collapsible'
import {
  SidebarMenuSub,
  SidebarMenuSubButton,
  SidebarMenuSubItem,
} from '@mts241alikhlash/ui/sidebar'
import type { SubMenuItem } from '@mts241alikhlash/web-shared/types/menu.types'

defineProps<{
  items: SubMenuItem[]
  isActive: (sub: SubMenuItem, siblings: SubMenuItem[]) => boolean
}>()

const emit = defineEmits<{ navigate: [] }>()
</script>

<template>
  <SidebarMenuSub>
    <template
      v-for="subItem in items"
      :key="subItem.key ?? subItem.title"
    >
      <Collapsible
        v-if="subItem.items?.length"
        as-child
        :default-open="isActive(subItem, items)"
        class="group/sub-collapsible"
      >
        <SidebarMenuSubItem>
          <CollapsibleTrigger as-child>
            <SidebarMenuSubButton
              as="button"
              type="button"
              :is-active="isActive(subItem, items)"
            >
              <span
                class="min-w-0 truncate"
                :title="subItem.title"
                >{{ subItem.title }}</span
              >
              <ChevronRight
                class="ml-auto shrink-0 transition-transform duration-200 group-data-[state=open]/sub-collapsible:rotate-90"
              />
            </SidebarMenuSubButton>
          </CollapsibleTrigger>
          <CollapsibleContent>
            <NavMainSubList
              :items="subItem.items"
              :is-active="isActive"
              @navigate="emit('navigate')"
            />
          </CollapsibleContent>
        </SidebarMenuSubItem>
      </Collapsible>

      <SidebarMenuSubItem v-else>
        <SidebarMenuSubButton
          as-child
          :is-active="isActive(subItem, items)"
        >
          <RouterLink
            :to="subItem.url"
            @click="emit('navigate')"
          >
            <span
              class="min-w-0 truncate"
              :title="subItem.title"
              >{{ subItem.title }}</span
            >
          </RouterLink>
        </SidebarMenuSubButton>
      </SidebarMenuSubItem>
    </template>
  </SidebarMenuSub>
</template>
