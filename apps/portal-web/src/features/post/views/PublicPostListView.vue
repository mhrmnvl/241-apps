<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { useRoute } from 'vue-router'
import { Button } from '@mts241alikhlash/ui/button'
import {
  queryInt,
  queryString,
  useQueryState,
} from '@mts241alikhlash/web-shared/composables/useQueryState'
import { usePublicCategoriesQuery } from '@/features/taxonomy'
import PagePagination from '@/shared/components/PagePagination.vue'
import PublicPageHead from '@/shared/components/PublicPageHead.vue'
import SearchField from '@/shared/components/SearchField.vue'
import PostCard from '../components/PostCard.vue'
import SavedReadings from '../components/SavedReadings.vue'
import { usePublicPostsListQuery } from '../composables/usePublicPosts'
import { POST_TYPE_LABELS, normalizePostType } from '../types'
import { Empty, EmptyHeader, EmptyTitle } from '@mts241alikhlash/ui/empty'
import { ServiceUnavailable } from '@mts241alikhlash/ui'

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
    <PublicPageHead :title="heading">
      <p>Kabar dan informasi terbaru dari MTs Persis 241 Al-Ikhlash.</p>
    </PublicPageHead>

    <SavedReadings />

    <div class="explorer-tabs items-end">
      <Button
        :variant="categorySlug ? 'outline' : 'default'"
        :aria-pressed="!categorySlug"
        @click="selectCategory('')"
      >
        Semua
      </Button>
      <Button
        v-for="category in categories"
        :key="category.id"
        :variant="categorySlug === category.slug ? 'default' : 'outline'"
        :aria-pressed="categorySlug === category.slug"
        @click="selectCategory(category.slug)"
      >
        {{ category.name }}
        <span class="ml-1.5 text-xs opacity-70">
          {{ category.publishedCount }}
        </span>
      </Button>

      <form
        class="explorer-tabs w-full items-end sm:ml-auto sm:w-auto"
        @submit.prevent="submitSearch"
      >
        <div class="flex-1 sm:w-56">
          <SearchField
            v-model="searchDraft"
            :label="`Cari ${heading.toLowerCase()}`"
            placeholder="Misalnya lomba"
          />
        </div>
        <Button
          type="submit"
          variant="outline"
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

    <ServiceUnavailable
      v-else-if="postsQuery.isError.value"
      subject="Konten"
      message="Periksa koneksi internet, lalu coba lagi."
      :retry="postsQuery.refetch"
    />

    <Empty v-else-if="items.length === 0"
      ><EmptyHeader
        ><EmptyTitle>
          <template v-if="hasFilters">
            Tidak ada {{ heading.toLowerCase() }} yang cocok dengan filter ini.
          </template>
          <template v-else>Belum ada {{ heading.toLowerCase() }}.</template>
        </EmptyTitle></EmptyHeader
      ></Empty
    >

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
