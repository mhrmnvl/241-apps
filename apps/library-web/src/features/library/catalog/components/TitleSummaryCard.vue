<script setup lang="ts">
import { Plus } from '@lucide/vue'
import { PageCard, ServiceUnavailable } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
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
  <PageCard
    :title="title?.title ?? 'Detail Judul'"
    back-label="Kembali ke Katalog"
    @back="emit('back')"
  >
    <template #actions>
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
    </template>

    <ServiceUnavailable
      v-if="error"
      subject="Detail judul buku"
      message="Data buku tidak dapat diambil."
      :retry="() => emit('retry')"
    />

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
  </PageCard>
</template>
