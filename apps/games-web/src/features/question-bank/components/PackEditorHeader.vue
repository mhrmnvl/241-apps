<script setup lang="ts">
import { Download, Pencil, Play, Plus } from '@lucide/vue'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import type { QuestionPack } from '../domain/types'

defineProps<{
  pack: QuestionPack
}>()

const emit = defineEmits<{
  addQuestion: []
  editMeta: []
  exportJson: []
}>()
</script>

<template>
  <section class="flex flex-wrap items-start justify-between gap-4">
    <div class="space-y-1">
      <div class="flex flex-wrap items-center gap-2">
        <Badge variant="secondary">{{ pack.subject || 'Umum' }}</Badge>
        <Badge variant="outline">{{ pack.questions.length }} soal</Badge>
      </div>
      <h1 class="text-2xl font-bold tracking-tight">{{ pack.title }}</h1>
      <p
        v-if="pack.description"
        class="text-sm text-muted-foreground"
      >
        {{ pack.description }}
      </p>
    </div>

    <div class="flex flex-wrap gap-2">
      <Button
        type="button"
        @click="emit('addQuestion')"
      >
        <Plus class="size-4" />
        Tambah Soal
      </Button>
      <Button
        type="button"
        variant="outline"
        @click="emit('editMeta')"
      >
        <Pencil class="size-4" />
        Ubah Info
      </Button>
      <Button
        type="button"
        variant="outline"
        @click="emit('exportJson')"
      >
        <Download class="size-4" />
        Ekspor JSON
      </Button>
      <Button
        v-if="pack.questions.length > 0"
        as-child
        variant="secondary"
      >
        <router-link
          :to="{ name: 'mystery-box-setup', query: { packId: pack.id } }"
        >
          <Play class="size-4" />
          Mainkan
        </router-link>
      </Button>
    </div>
  </section>
</template>
