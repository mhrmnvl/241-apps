<script setup lang="ts">
import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import { computed } from 'vue'
import { RouterLink } from 'vue-router'
import { Badge } from '@mts241alikhlash/ui/badge'
import { POST_TYPE_ROUTE_PATHS, type PostSummary } from '../types'

const props = defineProps<{ post: PostSummary }>()

const to = computed(
  () => `${POST_TYPE_ROUTE_PATHS[props.post.type]}/${props.post.slug}`,
)

const publishedLabel = computed(() =>
  formatDate(props.post.publishedAt, 'long'),
)
</script>

<template>
  <RouterLink
    :to="to"
    class="group link-card flex flex-col"
  >
    <span
      v-if="post.coverImageUrl"
      class="marker-photo"
    >
      <img
        :src="post.coverImageUrl"
        :alt="post.coverAltText ?? ''"
        loading="lazy"
      />
    </span>

    <div class="flex flex-1 flex-col gap-2 p-5">
      <div class="flex items-center gap-2">
        <Badge
          v-if="post.category"
          variant="secondary"
        >
          {{ post.category.name }}
        </Badge>
        <span class="text-sm text-muted-foreground">{{ publishedLabel }}</span>
      </div>

      <h3 class="card-heading group-hover:text-primary">
        {{ post.title }}
      </h3>

      <p class="line-clamp-3 text-sm text-muted-foreground">
        {{ post.summary }}
      </p>
    </div>
  </RouterLink>
</template>
