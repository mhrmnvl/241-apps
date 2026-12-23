<script setup lang="ts">
import { formatDateTime } from '@mts241alikhlash/web-shared/utils/format'
import { Bell, CircleDashed } from '@lucide/vue'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { ScrollArea } from '@mts241alikhlash/ui/scroll-area'
import type { NotificationDto } from '../types'

defineProps<{
  notifications: NotificationDto[]
  unreadCount: number
  isError: boolean
  markingRead: boolean
}>()

const emit = defineEmits<{
  markAllRead: []
  retry: []
}>()
</script>

<template>
  <Card
    gap="none"
    class="overflow-hidden"
  >
    <CardHeader
      standard
      class="flex flex-row items-center justify-between gap-2"
    >
      <CardTitle
        size="md"
        class="flex items-center gap-2"
      >
        <Bell class="size-4" />
        Notifikasi
        <Badge
          v-if="unreadCount > 0"
          variant="default"
        >
          {{ unreadCount }}
        </Badge>
      </CardTitle>
      <Button
        v-if="unreadCount > 0"
        variant="ghost"
        size="sm"
        :disabled="markingRead"
        @click="emit('markAllRead')"
      >
        Tandai semua dibaca
      </Button>
    </CardHeader>
    <CardContent variant="flush">
      <div
        v-if="isError"
        class="space-y-2 p-4 text-control"
      >
        <p>Notifikasi gagal dimuat.</p>
        <Button
          variant="outline"
          size="sm"
          @click="emit('retry')"
        >
          Coba lagi
        </Button>
      </div>
      <p
        v-else-if="notifications.length === 0"
        class="flex items-center gap-2 p-4 text-control text-muted-foreground"
      >
        <CircleDashed class="size-4" />
        Belum ada notifikasi.
      </p>
      <ScrollArea
        v-else
        class="max-h-96"
      >
        <ul class="divide-y">
          <li
            v-for="notification in notifications"
            :key="notification.id"
            class="space-y-1 p-4 text-control"
            :class="notification.readAt ? 'opacity-70' : 'bg-primary/5'"
          >
            <p class="flex items-center gap-2 font-medium">
              <span
                v-if="!notification.readAt"
                class="size-2 shrink-0 rounded-full bg-primary"
                aria-label="Belum dibaca"
              />
              {{ notification.title }}
            </p>
            <p class="whitespace-pre-line text-muted-foreground">
              {{ notification.message }}
            </p>
            <p class="text-xs text-muted-foreground">
              {{ formatDateTime(notification.createdAt) }}
            </p>
          </li>
        </ul>
      </ScrollArea>
    </CardContent>
  </Card>
</template>
