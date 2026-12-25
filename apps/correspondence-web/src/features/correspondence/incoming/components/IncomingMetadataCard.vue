<script setup lang="ts">
import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import { Pencil, Trash2 } from '@lucide/vue'
import { ActionTrail, PageCard, ServiceUnavailable } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import {
  formatAgendaNumber,
  INCOMING_URGENCY_LABELS,
  INCOMING_URGENCY_VARIANTS,
} from '../schemas/incomingSchemas'
import type { IncomingLetter } from '../types'

defineProps<{
  letter: IncomingLetter | null
  pending: boolean
  error: boolean
  canUpdate: boolean
  canDelete: boolean
}>()

const emit = defineEmits<{
  back: []
  edit: []
  delete: []
  retry: []
}>()
</script>

<template>
  <PageCard
    :title="letter?.subject ?? 'Detail Surat Masuk'"
    back-label="Kembali ke surat masuk"
    @back="emit('back')"
  >
    <template #badge>
      <Badge
        v-if="letter"
        :variant="INCOMING_URGENCY_VARIANTS[letter.urgency]"
      >
        {{ INCOMING_URGENCY_LABELS[letter.urgency] }}
      </Badge>
    </template>

    <template #actions>
      <div
        v-if="letter && (canUpdate || canDelete)"
        class="flex flex-wrap items-center gap-2"
      >
        <Button
          v-if="canUpdate"
          type="button"
          variant="outline"
          data-testid="edit-incoming-button"
          @click="emit('edit')"
        >
          <Pencil aria-hidden="true" />
          Ubah
        </Button>
        <Button
          v-if="canDelete"
          type="button"
          variant="destructive"
          data-testid="delete-incoming-button"
          @click="emit('delete')"
        >
          <Trash2 aria-hidden="true" />
          Hapus
        </Button>
      </div>
    </template>

    <div
      v-if="pending"
      class="space-y-3"
    >
      <Skeleton class="h-8 w-64" />
      <Skeleton class="h-24 w-full" />
    </div>

    <ServiceUnavailable
      v-else-if="error || !letter"
      subject="Surat masuk"
      message="Data surat masuk tidak dapat dimuat atau tidak ditemukan."
      :retry="() => emit('retry')"
    />

    <template v-else>
      <dl
        class="flex flex-wrap items-start justify-between gap-x-6 gap-y-2 rounded-md border bg-muted/30 px-4 py-2"
      >
        <div class="flex flex-col gap-0.5">
          <dt class="text-control text-muted-foreground">No. Agenda</dt>
          <dd class="text-control font-medium text-foreground tabular-nums">
            {{ formatAgendaNumber(letter.agendaYear, letter.agendaNumber) }}
          </dd>
        </div>
        <div class="flex flex-col gap-0.5">
          <dt class="text-control text-muted-foreground">Nomor Surat Asal</dt>
          <dd class="text-control font-medium text-foreground tabular-nums">
            {{ letter.originLetterNumber }}
          </dd>
        </div>
        <div class="flex flex-col gap-0.5">
          <dt class="text-control text-muted-foreground">Pengirim</dt>
          <dd class="text-control font-medium text-foreground">
            {{ letter.senderName }}
          </dd>
        </div>
        <div class="flex flex-col gap-0.5">
          <dt class="text-control text-muted-foreground">Tanggal Surat</dt>
          <dd class="text-control font-medium text-foreground">
            {{ formatDate(letter.letterDate, 'long') }}
          </dd>
        </div>
        <div class="flex flex-col gap-0.5">
          <dt class="text-control text-muted-foreground">Tanggal Terima</dt>
          <dd class="text-control font-medium text-foreground">
            {{ formatDate(letter.receivedDate, 'long') }}
          </dd>
        </div>
      </dl>

      <div class="space-y-1">
        <p class="text-control font-medium text-muted-foreground">
          Ringkasan Isi Surat
        </p>
        <p class="whitespace-pre-line text-control text-foreground">
          {{ letter.summary || 'Tidak ada ringkasan.' }}
        </p>
      </div>

      <ActionTrail
        :actions="[['Dicatat', letter.createdByName, letter.createdAt]]"
      />

      <slot />
    </template>
  </PageCard>
</template>
