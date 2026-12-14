<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'

defineProps<{
  wide: boolean
  loading: boolean
  finished: boolean
  notStored: boolean
  remainingLabel: string
  examTitle: string | null
  hasCurrent: boolean
  error: string | null
}>()

const emit = defineEmits<{
  leave: []
  openList: []
}>()
</script>

<template>
  <img
    src="/istiqra.webp"
    alt=""
    aria-hidden="true"
    class="pointer-events-none fixed -right-16 bottom-0 w-80 select-none opacity-[0.045]"
  />
  <header
    class="z-20 flex h-[54px] shrink-0 items-center justify-between gap-3 border-b border-border bg-card px-4"
  >
    <img
      src="/logo-name.webp"
      alt="MTs Persis 241 Al-Ikhlash"
      class="h-7 w-auto"
      decoding="async"
    />
    <span
      v-if="!wide && !loading && !finished"
      class="text-[19px] font-bold"
      :class="
        remainingLabel <= '05:00' ? 'text-destructive' : 'text-foreground'
      "
    >
      {{ remainingLabel }}
    </span>
  </header>

  <main
    class="relative flex min-h-0 w-full flex-1 flex-col overflow-hidden"
    :class="wide ? 'gap-2 p-2' : 'gap-3 px-4 py-3'"
  >
    <slot
      v-if="loading"
      name="loading"
    />

    <Card
      v-else-if="finished"
      gap="none"
      class="overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Ujian sudah dikumpulkan</CardTitle>
      </CardHeader>
      <CardContent
        variant="standard"
        class="space-y-3 text-center"
      >
        <p
          v-if="notStored"
          class="text-control text-warning"
        >
          Ujian sudah berakhir di server. Jawaban terakhir belum tersimpan dan
          masih menunggu koneksi.
        </p>
        <p
          v-else
          class="text-control text-muted-foreground"
        >
          Jawaban Anda tersimpan. Menunggu penilaian guru bila ada soal uraian.
        </p>
        <Button
          size="sm"
          @click="emit('leave')"
        >
          Kembali ke daftar
        </Button>
      </CardContent>
    </Card>

    <template v-else>
      <Card
        v-if="error"
        gap="none"
        class="shrink-0 overflow-hidden"
      >
        <CardContent variant="standard">
          <p class="text-control text-destructive">{{ error }}</p>
        </CardContent>
      </Card>

      <div
        v-if="!wide && hasCurrent"
        class="flex shrink-0 items-center gap-3 rounded-[10px] border border-border bg-card px-3.5 py-2.5"
      >
        <span class="min-w-0 flex-1 truncate text-sm font-semibold">
          {{ examTitle ?? '-' }}
        </span>
        <button
          type="button"
          class="flex h-8 shrink-0 items-center gap-2 rounded-lg border border-border bg-card px-2.5 text-control font-medium text-primary"
          @click="emit('openList')"
        >
          <svg
            viewBox="0 0 16 16"
            class="size-4 fill-primary"
            aria-hidden="true"
          >
            <rect
              x="1"
              y="1"
              width="6"
              height="6"
              rx="1.5"
            />
            <rect
              x="9"
              y="1"
              width="6"
              height="6"
              rx="1.5"
            />
            <rect
              x="1"
              y="9"
              width="6"
              height="6"
              rx="1.5"
            />
            <rect
              x="9"
              y="9"
              width="6"
              height="6"
              rx="1.5"
            />
          </svg>
          Daftar Soal
        </button>
      </div>

      <slot />
    </template>
  </main>
</template>
