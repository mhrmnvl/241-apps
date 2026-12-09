<script setup lang="ts">
import { Tabs, TabsList, TabsTrigger } from '@mts241alikhlash/ui/tabs'
import type { LauncherTile } from '../types'
import LauncherAppTile from './LauncherAppTile.vue'

defineProps<{
  categories: readonly string[]
  tiles: readonly LauncherTile[]
  appCount: number
  loaded: boolean
  query: string
}>()

const category = defineModel<string>('category', { required: true })
</script>

<template>
  <div class="flex min-h-0 flex-col gap-3 xl:col-span-2">
    <Tabs
      v-if="categories.length > 1"
      v-model="category"
    >
      <TabsList aria-label="Kategori aplikasi">
        <TabsTrigger value="all">Semua</TabsTrigger>
        <TabsTrigger
          v-for="title in categories"
          :key="title"
          :value="title"
        >
          {{ title }}
        </TabsTrigger>
      </TabsList>
    </Tabs>

    <ul
      v-if="tiles.length > 0"
      class="grid flex-1 auto-rows-[minmax(9rem,1fr)] grid-cols-2 gap-3 xl:grid-cols-4"
    >
      <LauncherAppTile
        v-for="app in tiles"
        :key="app.key"
        :app="app"
      />
    </ul>

    <p
      v-if="appCount > 0 && tiles.length === 0"
      class="text-sm text-muted-foreground"
    >
      Tidak ada aplikasi yang cocok dengan pencarian "{{ query.trim() }}".
    </p>
    <p
      v-else-if="loaded && appCount === 0"
      class="text-sm text-muted-foreground"
    >
      Akun Anda belum terhubung ke aplikasi mana pun. Minta admin menambahkan
      peran untuk akun Anda.
    </p>
  </div>
</template>
