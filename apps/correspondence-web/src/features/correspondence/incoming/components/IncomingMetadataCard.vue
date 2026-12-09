<script setup lang="ts">
import { Pencil, RefreshCw, Trash2 } from '@lucide/vue'
import { BackButton } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import { formatGregorianDate } from '@/features/correspondence/outgoing/utils/hijriDate'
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
  <Card
    gap="none"
    class="flex min-h-0 flex-1 flex-col overflow-hidden"
  >
    <CardHeader standard>
      <div class="flex min-w-0 items-center gap-2">
        <BackButton
          label="Kembali ke surat masuk"
          @click="emit('back')"
        />
        <CardTitle
          size="lg"
          class="truncate"
        >
          {{ letter?.subject ?? 'Detail Surat Masuk' }}
        </CardTitle>
        <Badge
          v-if="letter"
          :variant="INCOMING_URGENCY_VARIANTS[letter.urgency]"
        >
          {{ INCOMING_URGENCY_LABELS[letter.urgency] }}
        </Badge>
      </div>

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
    </CardHeader>

    <CardContent
      class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto px-4 pt-2 pb-4"
    >
      <div
        v-if="pending"
        class="space-y-3"
      >
        <Skeleton class="h-8 w-64" />
        <Skeleton class="h-24 w-full" />
      </div>

      <Alert
        v-else-if="error || !letter"
        variant="destructive"
        role="alert"
      >
        <AlertTitle>Gagal memuat surat masuk</AlertTitle>
        <AlertDescription
          class="flex flex-wrap items-center justify-between gap-2"
        >
          <span>Data surat masuk tidak dapat dimuat atau tidak ditemukan.</span>
          <div class="flex flex-wrap items-center gap-2">
            <Button
              type="button"
              variant="outline"
              @click="emit('back')"
            >
              Kembali ke surat masuk
            </Button>
            <Button
              type="button"
              variant="outline"
              @click="emit('retry')"
            >
              <RefreshCw aria-hidden="true" />
              Muat Ulang
            </Button>
          </div>
        </AlertDescription>
      </Alert>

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
              {{ formatGregorianDate(letter.letterDate) }}
            </dd>
          </div>
          <div class="flex flex-col gap-0.5">
            <dt class="text-control text-muted-foreground">Tanggal Terima</dt>
            <dd class="text-control font-medium text-foreground">
              {{ formatGregorianDate(letter.receivedDate) }}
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

        <slot />
      </template>
    </CardContent>
    <CardFooter plain />
  </Card>
</template>
