<script setup lang="ts">
import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import { ActionTrail } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import {
  DISPOSITION_STATUS_LABELS,
  DISPOSITION_STATUS_VARIANTS,
  formatAgendaNumber,
  INCOMING_URGENCY_LABELS,
  INCOMING_URGENCY_VARIANTS,
} from '@/features/correspondence/incoming/schemas/incomingSchemas'
import type { MyDisposition } from '../types'

defineProps<{
  disposition: MyDisposition
}>()
</script>

<template>
  <div class="space-y-4">
    <dl
      class="flex flex-wrap items-start justify-between gap-x-6 gap-y-2 rounded-md border bg-muted/30 px-4 py-2"
    >
      <div class="flex flex-col gap-0.5">
        <dt class="text-control text-muted-foreground">No. Agenda</dt>
        <dd class="text-control font-medium text-foreground tabular-nums">
          {{
            formatAgendaNumber(
              disposition.incomingLetter.agendaYear,
              disposition.incomingLetter.agendaNumber,
            )
          }}
        </dd>
      </div>
      <div class="flex flex-col gap-0.5">
        <dt class="text-control text-muted-foreground">Nomor Surat Asal</dt>
        <dd class="text-control font-medium text-foreground tabular-nums">
          {{ disposition.incomingLetter.originLetterNumber }}
        </dd>
      </div>
      <div class="flex flex-col gap-0.5">
        <dt class="text-control text-muted-foreground">Pengirim</dt>
        <dd class="text-control font-medium text-foreground">
          {{ disposition.incomingLetter.senderName }}
        </dd>
      </div>
      <div class="flex flex-col gap-0.5">
        <dt class="text-control text-muted-foreground">Tanggal Terima</dt>
        <dd class="text-control font-medium text-foreground">
          {{ formatDate(disposition.incomingLetter.receivedDate, 'long') }}
        </dd>
      </div>
      <div class="flex flex-col gap-0.5">
        <dt class="text-control text-muted-foreground">Sifat</dt>
        <dd>
          <Badge
            :variant="
              INCOMING_URGENCY_VARIANTS[disposition.incomingLetter.urgency]
            "
          >
            {{ INCOMING_URGENCY_LABELS[disposition.incomingLetter.urgency] }}
          </Badge>
        </dd>
      </div>
      <div class="flex flex-col gap-0.5">
        <dt class="text-control text-muted-foreground">Status</dt>
        <dd>
          <Badge :variant="DISPOSITION_STATUS_VARIANTS[disposition.status]">
            {{ DISPOSITION_STATUS_LABELS[disposition.status] }}
          </Badge>
        </dd>
      </div>
      <div class="flex flex-col gap-0.5">
        <dt class="text-control text-muted-foreground">Tenggat</dt>
        <dd class="text-control font-medium text-foreground">
          {{ formatDate(disposition.dueDate, 'long') }}
        </dd>
      </div>
      <div
        v-if="disposition.completedAt"
        class="flex flex-col gap-0.5"
      >
        <dt class="text-control text-muted-foreground">Selesai</dt>
        <dd class="text-control font-medium text-foreground">
          {{ formatDate(disposition.completedAt, 'long') }}
        </dd>
      </div>
    </dl>

    <div class="space-y-1 rounded-md border p-3">
      <p class="text-control font-medium text-muted-foreground">
        Instruksi Disposisi
      </p>
      <p class="whitespace-pre-line text-control text-foreground">
        {{ disposition.instruction }}
      </p>
      <ActionTrail
        :actions="[
          ['Diberikan', disposition.assignedByName, disposition.createdAt],
        ]"
      />
    </div>

    <div
      v-if="disposition.incomingLetter.summary"
      class="space-y-1 rounded-md border p-3"
    >
      <p class="text-control font-medium text-muted-foreground">
        Ringkasan Isi Surat
      </p>
      <p class="whitespace-pre-line text-control text-foreground">
        {{ disposition.incomingLetter.summary }}
      </p>
    </div>

    <div
      v-if="disposition.completionNote"
      class="space-y-1 rounded-md border bg-muted/30 p-3"
    >
      <p class="text-control font-medium text-muted-foreground">
        Catatan Tindak Lanjut
      </p>
      <p class="whitespace-pre-line text-control text-foreground">
        {{ disposition.completionNote }}
      </p>
    </div>
  </div>
</template>
