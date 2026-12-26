<script setup lang="ts">
import { ExternalLink } from '@lucide/vue'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { buildSocialUrl } from '@mts241alikhlash/web-shared/utils/social-url'
import type { SchoolUnitSocialMedia } from '../types'

defineProps<{
  socialMedias: SchoolUnitSocialMedia[]
}>()
</script>

<template>
  <Card gap="none">
    <CardHeader standard>
      <CardTitle size="md">Media Sosial</CardTitle>
    </CardHeader>
    <CardContent variant="standard">
      <dl
        v-if="socialMedias.length > 0"
        class="grid gap-x-6 gap-y-3 sm:grid-cols-2 lg:grid-cols-4"
      >
        <div
          v-for="item in socialMedias"
          :key="item.name"
          class="flex min-w-0 flex-col gap-0.5"
        >
          <dt class="text-muted-foreground">{{ item.name }}</dt>
          <dd class="font-medium">
            <a
              :href="buildSocialUrl(item.baseUrl, item.username) ?? undefined"
              target="_blank"
              rel="noreferrer"
              class="inline-flex items-center gap-1.5 break-all text-primary hover:underline"
            >
              {{ item.username }}
              <ExternalLink class="size-3 shrink-0" />
            </a>
          </dd>
        </div>
      </dl>
      <p
        v-else
        class="text-muted-foreground"
      >
        Media sosial belum diisi.
      </p>
    </CardContent>
  </Card>
</template>
