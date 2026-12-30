<script setup lang="ts">
import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import { computed, watch } from 'vue'
import { Paperclip } from '@lucide/vue'
import { RouterLink, useRoute, useRouter } from 'vue-router'
import { NotFoundView } from '@mts241alikhlash/platform/auth'
import { Badge } from '@mts241alikhlash/ui/badge'
import { ServiceRequestError } from '@/shared/api/clients'
import SafePortalHtml from '@/shared/components/SafePortalHtml.vue'
import ShareLinks from '@/shared/components/ShareLinks.vue'
import PublicPageHead from '@/shared/components/PublicPageHead.vue'
import PostCard from '../components/PostCard.vue'
import SaveReadingButton from '../components/SaveReadingButton.vue'
import {
  usePublicPostDetailQuery,
  useRelatedPostsQuery,
} from '../composables/usePublicPosts'
import {
  POST_TYPE_API_SLUGS,
  POST_TYPE_LABELS,
  POST_TYPE_ROUTE_PATHS,
  normalizePostType,
} from '../types'
import { readingMinutes } from '../utils/readingMinutes'
import { ServiceUnavailable } from '@mts241alikhlash/ui'

const route = useRoute()
const router = useRouter()

const postType = computed(() => normalizePostType(route.meta.postType))
const apiTypeSlug = computed(() => POST_TYPE_API_SLUGS[postType.value])
const listPath = computed(() => POST_TYPE_ROUTE_PATHS[postType.value])
const routeSlug = computed(() => String(route.params.slug ?? ''))

const detailQuery = usePublicPostDetailQuery(apiTypeSlug, routeSlug)
const post = computed(() => detailQuery.data.value ?? null)
const canonicalSlug = computed(() => post.value?.slug ?? null)
const relatedQuery = useRelatedPostsQuery(apiTypeSlug, canonicalSlug)

watch(
  () => [post.value?.slug, routeSlug.value] as const,
  ([resolvedSlug, currentSlug]) => {
    if (!resolvedSlug || !currentSlug || resolvedSlug === currentSlug) return
    void router.replace({
      path: `${listPath.value}/${encodeURIComponent(resolvedSlug)}`,
      query: route.query,
    })
  },
  { immediate: true },
)

const isNotFound = computed(() => {
  const err = detailQuery.error.value
  return err instanceof ServiceRequestError && err.response.status === 404
})
const related = computed(() => relatedQuery.data.value ?? [])
</script>

<template>
  <p
    v-if="detailQuery.isPending.value"
    class="text-center text-sm text-muted-foreground"
  >
    Memuat…
  </p>

  <NotFoundView v-else-if="isNotFound" />

  <ServiceUnavailable
    v-else-if="detailQuery.isError.value || !post"
    subject="Konten"
    message="Periksa koneksi internet, lalu coba lagi."
    :retry="detailQuery.refetch"
  />

  <article v-else>
    <PublicPageHead
      :title="post.title"
      class="page-head--reading"
    >
      <template #lead>
        <p class="page-facts">
          <RouterLink :to="listPath">
            {{ POST_TYPE_LABELS[post.type] }}
          </RouterLink>
          <span>{{ formatDate(post.publishedAt, 'long') }}</span>
          <span>{{ post.authorName }}</span>
          <span>{{ readingMinutes(post.body) }} menit baca</span>
        </p>
      </template>
      <div class="flex flex-wrap items-center gap-3">
        <SaveReadingButton
          :key="post.slug"
          :path="`${listPath}/${post.slug}`"
          :title="post.title"
        />
        <Badge
          v-if="post.category"
          variant="secondary"
        >
          {{ post.category.name }}
        </Badge>
      </div>
    </PublicPageHead>

    <div class="mx-auto max-w-3xl space-y-6">
      <figure
        v-if="post.coverImageUrl"
        class="marker-photo photo-whole"
      >
        <img
          :src="post.coverImageUrl"
          :alt="post.coverAltText ?? post.title"
        />
      </figure>

      <SafePortalHtml :html="post.body" />

      <div
        v-if="post.attachmentUrl"
        class="marker-panel marker-panel--white p-4"
      >
        <a
          :href="post.attachmentUrl"
          target="_blank"
          rel="noopener noreferrer"
          class="inline-flex items-center gap-2 text-sm font-medium text-primary hover:underline"
        >
          <Paperclip class="size-4" />
          Unduh lampiran
        </a>
      </div>

      <div
        v-if="post.tags.length > 0"
        class="flex flex-wrap items-center gap-2 rule-above pt-4"
      >
        <RouterLink
          v-for="tag in post.tags"
          :key="tag.id"
          :to="{ path: listPath, query: { tagSlug: tag.slug } }"
        >
          <Badge variant="outline">#{{ tag.name }}</Badge>
        </RouterLink>
      </div>

      <ShareLinks
        :key="post.slug"
        :title="post.title"
      />

      <section
        v-if="related.length > 0"
        class="rule-above grid gap-4 pt-6"
      >
        <h2 class="card-heading">Bacaan terkait</h2>
        <div class="grid gap-4 sm:grid-cols-2">
          <PostCard
            v-for="item in related"
            :key="item.id"
            :post="item"
          />
        </div>
      </section>
    </div>
  </article>
</template>
