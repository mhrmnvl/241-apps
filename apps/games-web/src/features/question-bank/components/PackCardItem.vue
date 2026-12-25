<script setup lang="ts">
import { Copy, Download, Pencil, Play, Trash2 } from '@lucide/vue'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardDescription,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import type { QuestionPack } from '../domain/types'

defineProps<{
  pack: QuestionPack
}>()

const emit = defineEmits<{
  export: [pack: QuestionPack]
  duplicate: [id: string]
  delete: [pack: QuestionPack]
}>()
</script>

<template>
  <Card data-testid="pack-card">
    <CardHeader>
      <div class="flex items-center justify-between gap-2">
        <Badge variant="secondary">
          {{ pack.subject || 'Umum' }}
        </Badge>
        <Badge variant="outline">{{ pack.questions.length }} soal</Badge>
      </div>
      <CardTitle>{{ pack.title }}</CardTitle>
      <CardDescription>
        {{ pack.description || 'Siap dipakai di mode game kelas.' }}
      </CardDescription>
    </CardHeader>
    <CardContent>
      <div class="flex flex-wrap gap-1.5">
        <Button
          as-child
          size="sm"
        >
          <router-link
            :to="{ name: 'mystery-box-setup', query: { packId: pack.id } }"
          >
            <Play class="size-3.5" />
            Mainkan
          </router-link>
        </Button>
        <Button
          as-child
          size="sm"
          variant="outline"
        >
          <router-link
            :to="{ name: 'question-bank-editor', params: { packId: pack.id } }"
          >
            <Pencil class="size-3.5" />
            Ubah Soal
          </router-link>
        </Button>
      </div>
    </CardContent>
    <CardFooter>
      <div class="flex w-full items-center justify-between gap-1">
        <Button
          type="button"
          size="sm"
          variant="ghost"
          @click="emit('export', pack)"
        >
          <Download class="size-3.5" />
          Ekspor
        </Button>
        <div class="flex items-center gap-1">
          <Button
            type="button"
            size="icon"
            variant="ghost"
            aria-label="Duplikasi paket"
            @click="emit('duplicate', pack.id)"
          >
            <Copy class="size-4" />
          </Button>
          <Button
            type="button"
            size="icon"
            variant="ghost"
            aria-label="Hapus paket"
            @click="emit('delete', pack)"
          >
            <Trash2 class="size-4 text-destructive" />
          </Button>
        </div>
      </div>
    </CardFooter>
  </Card>
</template>
