<script setup lang="ts">
import { RouterLink } from 'vue-router'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Badge } from '@mts241alikhlash/ui/badge'
import {
  formatCounselingDate,
  formatCounselingDateTime,
  formatLongDate,
} from '@/shared/format'
import {
  LETTER_STATUS_LABELS,
  LETTER_STATUS_VARIANTS,
  LETTER_TYPE_LABELS,
} from '@/shared/labels'
import type { LetterDetail } from '../types'

defineProps<{
  letter: LetterDetail
}>()
</script>

<template>
  <div class="space-y-4">
    <Alert
      v-if="letter.status === 'VOID'"
      variant="destructive"
      role="alert"
      data-testid="void-reason-alert"
    >
      <AlertTitle>Surat Telah Dibatalkan (VOID)</AlertTitle>
      <AlertDescription>
        Alasan: {{ letter.voidReason || '-' }}
        <span v-if="letter.voidedByName || letter.voidedAt">
          · Oleh {{ letter.voidedByName || '-' }} ({{
            formatCounselingDateTime(letter.voidedAt)
          }})
        </span>
      </AlertDescription>
    </Alert>

    <div
      class="flex flex-wrap items-start justify-between gap-3 rounded-md border bg-muted/20 p-4"
    >
      <div class="space-y-1">
        <div class="flex flex-wrap items-center gap-2">
          <Badge :variant="LETTER_STATUS_VARIANTS[letter.status]">
            {{ LETTER_STATUS_LABELS[letter.status] }}
          </Badge>
          <Badge variant="outline">
            {{ LETTER_TYPE_LABELS[letter.letterType] }}
          </Badge>
          <Badge
            v-if="letter.warningLevel"
            variant="destructive"
          >
            SP {{ letter.warningLevel }}
          </Badge>
        </div>
        <h2 class="text-base font-semibold">{{ letter.subject }}</h2>
        <p class="text-sm text-muted-foreground tabular-nums">
          Nomor: {{ letter.letterNumber ?? 'Draf (Belum Bernomor)' }} ·
          {{ letter.city }}, {{ formatLongDate(letter.letterDate) }}
        </p>
      </div>

      <div
        v-if="
          letter.linkedIncident || letter.linkedCase || letter.linkedActivity
        "
        class="flex flex-wrap items-center gap-2 text-xs"
      >
        <RouterLink
          v-if="letter.linkedIncident"
          :to="`/incidents/${letter.linkedIncident.id}`"
          class="rounded border bg-card px-2 py-1 text-primary hover:underline"
        >
          Insiden: {{ formatCounselingDate(letter.linkedIncident.occurredOn) }}
        </RouterLink>
        <RouterLink
          v-if="letter.linkedCase"
          :to="`/cases/${letter.linkedCase.id}`"
          class="rounded border bg-card px-2 py-1 text-primary hover:underline"
        >
          Kasus: {{ letter.linkedCase.caseNumber }}
        </RouterLink>
        <span
          v-if="letter.linkedActivity"
          class="rounded border bg-card px-2 py-1 text-muted-foreground"
        >
          Kegiatan: {{ letter.linkedActivity.title }}
        </span>
      </div>
    </div>

    <dl
      class="grid gap-3 rounded-md border p-4 text-sm sm:grid-cols-2 lg:grid-cols-4"
    >
      <div>
        <dt class="text-xs text-muted-foreground">Subjek / Santri</dt>
        <dd class="font-medium">
          <RouterLink
            v-if="letter.studentId && letter.studentName"
            :to="`/students/${letter.studentId}`"
            class="text-primary hover:underline"
          >
            {{ letter.studentName }}
          </RouterLink>
          <span v-else>{{
            letter.subjects.length > 0
              ? `${letter.subjects.length} peserta dispensasi`
              : '-'
          }}</span>
        </dd>
      </div>
      <div>
        <dt class="text-xs text-muted-foreground">Kepada / Penerima</dt>
        <dd class="font-medium">{{ letter.recipientName || '-' }}</dd>
      </div>
      <div>
        <dt class="text-xs text-muted-foreground">Dibuat Oleh</dt>
        <dd class="text-xs">
          {{ letter.createdByName || '-' }} ·
          {{ formatCounselingDateTime(letter.createdAt) }}
        </dd>
      </div>
      <div>
        <dt class="text-xs text-muted-foreground">Diterbitkan / Arsip Scan</dt>
        <dd class="text-xs">
          {{
            letter.issuedAt
              ? `${letter.issuedByName || '-'} · ${formatCounselingDateTime(letter.issuedAt)}`
              : 'Belum terbit'
          }}
          {{
            letter.signedArchive
              ? ` · Arsip: ${letter.signedArchive.originalName}`
              : ''
          }}
        </dd>
      </div>
    </dl>
  </div>
</template>
