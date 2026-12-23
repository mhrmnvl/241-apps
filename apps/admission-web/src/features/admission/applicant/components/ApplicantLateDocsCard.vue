<script setup lang="ts">
import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import { FileWarning } from '@lucide/vue'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import type { LateDocumentReminder } from '../domain/lateDocumentReminders'

defineProps<{
  reminders: LateDocumentReminder[]
}>()
</script>

<template>
  <Card
    v-if="reminders.length > 0"
    gap="none"
    class="overflow-hidden"
  >
    <CardHeader standard>
      <CardTitle
        size="md"
        class="flex items-center gap-2"
      >
        <FileWarning class="size-4 text-warning" />
        Berkas Susulan yang Belum Lengkap
      </CardTitle>
    </CardHeader>
    <CardContent variant="standard">
      <ul class="space-y-2 text-control">
        <li
          v-for="item in reminders"
          :key="item.name"
          class="rounded-md border p-3"
        >
          <p class="font-medium">{{ item.name }}</p>
          <p
            v-if="item.dueDate"
            class="text-xs text-muted-foreground"
          >
            Batas penyerahan: {{ formatDate(item.dueDate, 'long') }}
          </p>
          <p
            v-if="item.note"
            class="text-xs text-destructive"
          >
            Catatan: {{ item.note }}
          </p>
        </li>
      </ul>
    </CardContent>
  </Card>
</template>
