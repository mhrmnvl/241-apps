<script setup lang="ts">
import { computed, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { NotFoundView } from '@mts241alikhlash/platform/auth'
import { ServiceRequestError } from '@/shared/api/clients'
import SafePortalHtml from '@/shared/components/SafePortalHtml.vue'
import { usePublicPageQuery } from '../composables/usePages'

const route = useRoute()
const router = useRouter()

const pageSlug = computed(() => String(route.params.pageSlug ?? ''))
const pageQuery = usePublicPageQuery(pageSlug)
const page = computed(() => pageQuery.data.value ?? null)

watch(
  () => [page.value?.slug, pageSlug.value] as const,
  ([resolvedSlug, currentSlug]) => {
    if (!resolvedSlug || !currentSlug || resolvedSlug === currentSlug) return
    void router.replace({
      name: 'public-page',
      params: { pageSlug: resolvedSlug },
      query: route.query,
    })
  },
  { immediate: true },
)

const isNotFound = computed(() => {
  const err = pageQuery.error.value
  return err instanceof ServiceRequestError && err.response.status === 404
})
</script>

<template>
  <p
    v-if="pageQuery.isPending.value"
    class="text-center text-sm text-muted-foreground"
  >
    Memuat…
  </p>

  <NotFoundView v-else-if="isNotFound" />

  <div
    v-else-if="pageQuery.isError.value || !page"
    role="alert"
    class="rounded-lg border border-dashed p-6 text-center text-muted-foreground"
  >
    Halaman sedang tidak dapat dimuat. Silakan coba beberapa saat lagi.
  </div>

  <article
    v-else
    class="mx-auto max-w-3xl space-y-6"
  >
    <h1 class="text-3xl font-bold tracking-tight">{{ page.title }}</h1>
    <SafePortalHtml :html="page.body" />
  </article>
</template>
