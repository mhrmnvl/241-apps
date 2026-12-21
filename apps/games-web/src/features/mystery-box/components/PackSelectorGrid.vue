<script setup lang="ts">
import { Badge } from '@mts241alikhlash/ui/badge'
import { Label } from '@mts241alikhlash/ui/label'
import type { QuestionPack } from '@/features/question-bank/domain/types'

defineProps<{
  packs: QuestionPack[]
  selectedId: string
}>()

const emit = defineEmits<{
  'update:selectedId': [id: string]
}>()
</script>

<template>
  <div class="space-y-2">
    <Label>Pilih Paket Soal</Label>
    <div class="grid gap-2 sm:grid-cols-2">
      <button
        v-for="pack in packs"
        :key="pack.id"
        type="button"
        class="flex flex-col items-start gap-1 rounded-lg border p-3 text-left transition-colors"
        :class="
          selectedId === pack.id
            ? 'border-primary bg-primary/10'
            : 'border-border hover:bg-muted/60'
        "
        @click="emit('update:selectedId', pack.id)"
      >
        <div class="flex w-full items-center justify-between gap-2">
          <span class="font-medium">{{ pack.title }}</span>
          <Badge variant="outline">{{ pack.questions.length }} soal</Badge>
        </div>
        <span class="text-xs text-muted-foreground">
          {{ pack.subject || 'Umum' }}
        </span>
      </button>
    </div>
  </div>
</template>
