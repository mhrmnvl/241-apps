<script setup lang="ts">
import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import { RouterLink } from 'vue-router'
import { FilePlus2, FileText } from '@lucide/vue'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import {
  Empty,
  EmptyDescription,
  EmptyHeader,
  EmptyMedia,
  EmptyTitle,
} from '@mts241alikhlash/ui/empty'
import {
  LETTER_STATUS_LABELS,
  LETTER_STATUS_VARIANTS,
  LETTER_TYPE_LABELS,
} from '@/shared/labels'
import type { ActivityLinkedLetter } from '../types'

defineProps<{
  activityId: string
  letters: readonly ActivityLinkedLetter[]
  canCreateLetter: boolean
}>()
</script>

<template>
  <Card
    gap="none"
    class="shadow-none"
  >
    <CardHeader standard>
      <CardTitle size="md">
        Surat Dispensasi Terkait ({{ letters.length }})
      </CardTitle>
      <Button
        v-if="canCreateLetter"
        as-child
        variant="outline"
        size="sm"
        data-testid="create-activity-dispensation-letter"
      >
        <RouterLink
          :to="{
            path: '/letters/create',
            query: {
              activityId,
              letterType: 'DISPENSATION',
            },
          }"
        >
          <FilePlus2 aria-hidden="true" />
          Buat Surat Dispensasi
        </RouterLink>
      </Button>
    </CardHeader>

    <CardContent variant="standard">
      <Empty v-if="letters.length === 0">
        <EmptyHeader>
          <EmptyMedia variant="icon">
            <FileText aria-hidden="true" />
          </EmptyMedia>
          <EmptyTitle>Belum ada surat dispensasi terkait</EmptyTitle>
          <EmptyDescription>
            Surat dispensasi yang diterbitkan untuk kegiatan ini akan tampil di
            sini.
          </EmptyDescription>
        </EmptyHeader>
      </Empty>

      <div
        v-else
        class="space-y-3"
      >
        <RouterLink
          v-for="letter in letters"
          :key="letter.id"
          :to="`/letters/${letter.id}`"
          class="flex flex-wrap items-start justify-between gap-3 rounded-md border p-3 transition-colors hover:bg-muted/30"
        >
          <div class="min-w-0 space-y-1">
            <div class="flex flex-wrap items-center gap-2">
              <span class="text-sm font-medium">{{ letter.subject }}</span>
              <Badge variant="outline">
                {{ LETTER_TYPE_LABELS[letter.letterType] }}
              </Badge>
            </div>
            <p class="text-xs text-muted-foreground tabular-nums">
              {{ letter.letterNumber || 'Draf belum bernomor' }} ·
              {{ formatDate(letter.letterDate) }}
            </p>
          </div>
          <Badge :variant="LETTER_STATUS_VARIANTS[letter.status]">
            {{ LETTER_STATUS_LABELS[letter.status] }}
          </Badge>
        </RouterLink>
      </div>
    </CardContent>
  </Card>
</template>
