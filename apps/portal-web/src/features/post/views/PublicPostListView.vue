<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { useRoute } from 'vue-router'
import { Button } from '@mts241alikhlash/ui/button'
import { Input } from '@mts241alikhlash/ui/input'
import {
  queryInt,
  queryString,
  useQueryState,
} from '@mts241alikhlash/web-shared/composables/useQueryState'
import { usePublicCategoriesQuery } from '@/features/taxonomy'
import PagePagination from '@/shared/components/PagePagination.vue'
import PostCard from '../components/PostCard.vue'
import { usePublicPostsListQuery } from '../composables/usePublicPosts'
import { POST_TYPE_LABELS, normalizePostType } from '../types'

const route = useRoute()
const postType = computed(() => normalizePostType(route.meta.postType))
const heading = computed(() => POST_TYPE_LABELS[postType.value])

const page = useQueryState('page', queryInt(1))
const categorySlug = useQueryState('categorySlug', queryString(''))
const tagSlug = useQueryState('tagSlug', queryString(''))
const searchQuery = useQueryState('q', queryString(''))

const searchDraft = ref(searchQuery.value)
watch(searchQuery, (val) => {
  searchDraft.value = val
})

const categoriesQuery = usePublicCategoriesQuery()
const postsQuery = usePublicPostsListQuery(
  computed(() => ({
    type: postType.value,
    page: page.value,
    limit: 12,
    categorySlug: categorySlug.value || undefined,
    tagSlug: tagSlug.value || undefined,
    search: searchQuery.value || undefined,
  })),
)

const categories = computed(() => categoriesQuery.data.value ?? [])
const items = computed(() => postsQuery.data.value?.data ?? [])
const total = computed(() => postsQuery.data.value?.meta.total ?? 0)
const limit = computed(() => postsQuery.data.value?.meta.limit ?? 12)
const hasFilters = computed(() =>
  Boolean(categorySlug.value || tagSlug.value || searchQuery.value),
)

function selectCategory(slug: string) {
  categorySlug.value = slug
  page.value = 1
}

function submitSearch() {
  searchQuery.value = searchDraft.value.trim()
  page.value = 1
}

function clearFilters() {
  searchDraft.value = ''
  categorySlug.value = ''
  tagSlug.value = ''
  searchQuery.value = ''
  page.value = 1
}
</script>

<template>
  <div class="space-y-6">
    <header class="space-y-1">
      <h1 class="text-2xl font-semibold tracking-tight">{{ heading }}</h1>
      <p class="text-sm text-muted-foreground">
        Kabar dan informasi terbaru dari MTs Persis 241 Al-Ikhlash.
      </p>
    </header>

    <div class="flex flex-wrap items-center gap-2">
      <Button
        :variant="categorySlug ? 'outline' : 'default'"
        size="sm"
        @click="selectCategory('')"
      >
        Semua
      </Button>
      <Button
        v-for="category in categories"
        :key="category.id"
        :variant="categorySlug === category.slug ? 'default' : 'outline'"
        size="sm"
        @click="selectCategory(category.slug)"
      >
        {{ category.name }}
        <span class="ml-1.5 text-xs opacity-70">
          {{ category.publishedCount }}
        </span>
      </Button>

      <form
        class="ml-auto flex items-center gap-2"
        @submit.prevent="submitSearch"
      >
        <Input
          v-model="searchDraft"
          type="search"
          placeholder="Cari…"
          class="w-48"
          aria-label="Cari konten"
        />
        <Button
          type="submit"
          variant="outline"
          size="sm"
        >
          Cari
        </Button>
      </form>
    </div>

    <div
      v-if="hasFilters"
      class="flex items-center gap-2 text-sm text-muted-foreground"
    >
      <span v-if="tagSlug">Tag: {{ tagSlug }}</span>
      <span v-if="searchQuery">Pencarian: “{{ searchQuery }}”</span>
      <Button
        variant="link"
        size="sm"
        class="px-1"
        @click="clearFilters"
      >
        Hapus filter
      </Button>
    </div>

    <p
      v-if="postsQuery.isPending.value"
      class="text-center text-sm text-muted-foreground"
    >
      Memuat…
    </p>

    <div
      v-else-if="postsQuery.isError.value"
      role="alert"
      class="rounded-lg border border-dashed p-6 text-center text-muted-foreground"
    >
      Konten sedang tidak dapat dimuat. Silakan coba beberapa saat lagi.
    </div>

    <div
      v-else-if="items.length === 0"
      class="rounded-lg border border-dashed p-6 text-center text-muted-foreground"
    >
      <template v-if="hasFilters">
        Tidak ada {{ heading.toLowerCase() }} yang cocok dengan filter ini.
      </template>
      <template v-else>Belum ada {{ heading.toLowerCase() }}.</template>
    </div>

    <template v-else>
      <div class="grid gap-6 sm:grid-cols-2 lg:grid-cols-3">
        <PostCard
          v-for="item in items"
          :key="item.id"
          :post="item"
        />
      </div>

      <PagePagination
        :page="page"
        :total="total"
        :limit="limit"
        @update:page="page = $event"
      />
    </template>
  </div>
</template>
