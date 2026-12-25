<script setup lang="ts">
import { computed, ref } from 'vue'
import { useRouter } from 'vue-router'
import { Search } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import {
  CommandDialog,
  CommandEmpty,
  CommandGroup,
  CommandInput,
  CommandItem,
  CommandList,
} from '@mts241alikhlash/ui/command'
import type {
  MenuSection,
  SubMenuItem,
} from '@mts241alikhlash/web-shared/types/menu.types'

interface PageLink {
  title: string
  url: string
}

const props = defineProps<{ menuSections: MenuSection[] }>()

const router = useRouter()
const open = ref(false)

function linksOf(item: SubMenuItem, title = item.title): PageLink[] {
  if (item.items?.length) {
    return item.items.flatMap((sub) => linksOf(sub, `${title} · ${sub.title}`))
  }
  return item.url && item.url !== '#' ? [{ title, url: item.url }] : []
}

const groups = computed(() =>
  props.menuSections
    .flatMap((section) => section.items)
    .map((item) => ({
      heading: item.title,
      links: item.items?.length
        ? item.items.flatMap((sub) => linksOf(sub))
        : linksOf({ title: item.title, url: item.url }),
    }))
    .filter((group) => group.links.length > 0),
)

function openPage(url: string) {
  void router.push(url)
  open.value = false
}
</script>

<template>
  <Button
    variant="ghost"
    size="icon"
    aria-label="Cari halaman"
    class="hidden size-8 rounded-full bg-muted transition-colors hover:bg-muted/80 md:inline-flex"
    @click="open = true"
  >
    <Search class="size-4" />
  </Button>

  <CommandDialog v-model:open="open">
    <CommandInput placeholder="Ketik pencarian..." />
    <CommandList>
      <CommandEmpty>Tidak ada hasil yang ditemukan.</CommandEmpty>
      <CommandGroup
        v-for="group in groups"
        :key="group.heading"
        :heading="group.heading"
      >
        <CommandItem
          v-for="link in group.links"
          :key="link.url"
          :value="`${group.heading} ${link.title}`"
          @select="openPage(link.url)"
        >
          {{ link.title }}
        </CommandItem>
      </CommandGroup>
    </CommandList>
  </CommandDialog>
</template>
