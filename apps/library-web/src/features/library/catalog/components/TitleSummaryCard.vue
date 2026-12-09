<script setup lang="ts">
import { Plus } from '@lucide/vue'
import { BackButton } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import type { BookTitle } from '../types'

defineProps<{
  title: BookTitle | null
  canManage: boolean
  pending: boolean
  error: boolean
}>()

const emit = defineEmits<{
  back: []
  edit: []
  addCopy: []
  retry: []
}>()
</script>

<template>
  <Card
    gap="none"
    class="flex min-h-0 flex-1 flex-col overflow-hidden"
  >
    <CardHeader standard>
      <div class="flex min-w-0 items-center gap-3">
        <BackButton
          label="Kembali ke Katalog"
          @click="emit('back')"
        />
        <CardTitle
          size="lg"
          class="truncate"
        >
          {{ title?.title ?? 'Detail Judul' }}
        </CardTitle>
      </div>
      <div
        v-if="title && canManage"
        class="flex shrink-0 items-center gap-2"
      >
        <Button
          type="button"
          variant="outline"
          @click="emit('edit')"
        >
          Ubah Judul
        </Button>
        <Button
          type="button"
          data-testid="add-copy-button"
          @click="emit('addCopy')"
        >
          <Plus aria-hidden="true" />
          Tambah
        </Button>
      </div>
    </CardHeader>

    <CardContent
      class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto px-4 pt-2 pb-4"
    >
      <Alert
        v-if="error"
        variant="destructive"
        role="alert"
      >
        <AlertTitle>Gagal memuat detail judul buku</AlertTitle>
        <AlertDescription class="flex items-center justify-between gap-2">
          <span>Data buku tidak dapat diambil.</span>
          <Button
            type="button"
            variant="outline"
            @click="emit('retry')"
          >
            Muat Ulang
          </Button>
        </AlertDescription>
      </Alert>

      <div
        v-else-if="pending"
        class="space-y-4"
      >
        <Skeleton class="h-20 w-full rounded-lg" />
        <Skeleton class="h-48 w-full rounded-lg" />
      </div>

      <template v-else-if="title">
        <dl
          class="flex flex-wrap items-start justify-between gap-x-6 gap-y-2 rounded-md border bg-muted/30 px-4 py-2"
        >
          <div class="flex flex-col gap-0.5">
            <dt class="text-xs text-muted-foreground">Pengarang</dt>
            <dd class="text-sm font-medium">{{ title.author }}</dd>
          </div>
          <div class="flex flex-col gap-0.5">
            <dt class="text-xs text-muted-foreground">Kategori</dt>
            <dd class="text-sm font-medium">{{ title.categoryName }}</dd>
          </div>
          <div class="flex flex-col gap-0.5">
            <dt class="text-xs text-muted-foreground">Penerbit / Tahun</dt>
            <dd class="text-sm font-medium tabular-nums">
              {{ title.publisher ?? '-' }} · {{ title.publishYear ?? '-' }}
            </dd>
          </div>
          <div class="flex flex-col gap-0.5">
            <dt class="text-xs text-muted-foreground">ISBN / DDC / Rak</dt>
            <dd class="text-sm font-medium tabular-nums">
              {{ title.isbn ?? '-' }} · {{ title.ddcCode ?? '-' }} ·
              {{ title.shelfLocation ?? '-' }}
            </dd>
          </div>
          <div class="flex flex-col gap-0.5">
            <dt class="text-xs text-muted-foreground">Ketersediaan</dt>
            <dd class="text-sm font-medium tabular-nums">
              {{ title.availableCopies }} / {{ title.totalCopies }} eksemplar
            </dd>
          </div>
        </dl>

        <p
          v-if="title.description"
          class="text-sm text-muted-foreground"
        >
          {{ title.description }}
        </p>

        <slot />
      </template>
    </CardContent>
    <CardFooter plain />
  </Card>
</template>
