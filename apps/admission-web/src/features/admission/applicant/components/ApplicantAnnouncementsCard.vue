<script setup lang="ts">
import { formatDateTime } from '@mts241alikhlash/web-shared/utils/format'
import { CircleDashed, Megaphone } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { ScrollArea } from '@mts241alikhlash/ui/scroll-area'
import type { AnnouncementDto } from '../types'

defineProps<{
  announcements: AnnouncementDto[]
  isError: boolean
}>()

const emit = defineEmits<{ retry: [] }>()
</script>

<template>
  <Card
    gap="none"
    class="overflow-hidden"
  >
    <CardHeader standard>
      <CardTitle
        size="md"
        class="flex items-center gap-2"
      >
        <Megaphone class="size-4" />
        Pengumuman
      </CardTitle>
    </CardHeader>
    <CardContent variant="flush">
      <div
        v-if="isError"
        class="space-y-2 p-4 text-control"
      >
        <p>Pengumuman gagal dimuat.</p>
        <Button
          variant="outline"
          size="sm"
          @click="emit('retry')"
        >
          Coba lagi
        </Button>
      </div>
      <p
        v-else-if="announcements.length === 0"
        class="flex items-center gap-2 p-4 text-control text-muted-foreground"
      >
        <CircleDashed class="size-4" />
        Belum ada pengumuman dari panitia.
      </p>
      <ScrollArea
        v-else
        class="max-h-96"
      >
        <ul class="divide-y">
          <li
            v-for="announcement in announcements"
            :key="announcement.id"
            class="space-y-1 p-4 text-control"
          >
            <p class="font-medium">{{ announcement.title }}</p>
            <p class="whitespace-pre-line text-muted-foreground">
              {{ announcement.content }}
            </p>
            <p class="text-xs text-muted-foreground">
              {{ formatDateTime(announcement.publishedAt) }}
              <span v-if="announcement.wave">
                · {{ announcement.wave.name }}
              </span>
            </p>
          </li>
        </ul>
      </ScrollArea>
    </CardContent>
  </Card>
</template>
