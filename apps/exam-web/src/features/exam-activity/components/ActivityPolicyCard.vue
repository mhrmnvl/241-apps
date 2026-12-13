<script setup lang="ts">
import { SquarePen } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import type { ExamPolicy } from '../types'

defineProps<{
  policy: ExamPolicy
  canManageAll: boolean
}>()

const emit = defineEmits<{
  edit: []
}>()
</script>

<template>
  <Card
    gap="none"
    class="shrink-0"
  >
    <CardHeader standard>
      <CardTitle size="md">Kebijakan</CardTitle>
      <Button
        v-if="canManageAll"
        class="shrink-0"
        @click="emit('edit')"
      >
        <SquarePen class="size-4" />
        Ubah
      </Button>
    </CardHeader>
    <CardContent variant="standard">
      <div class="grid gap-4 sm:grid-cols-3">
        <div>
          <p class="mb-2 text-control font-medium">Pengawasan</p>
          <dl class="grid gap-y-2">
            <div class="flex flex-col gap-0.5">
              <dt class="text-control text-muted-foreground">
                Batas pelanggaran
              </dt>
              <dd class="font-medium">{{ policy.violationLimit }}</dd>
            </div>
            <div class="flex flex-col gap-0.5">
              <dt class="text-control text-muted-foreground">
                Ambang hilang fokus
              </dt>
              <dd class="font-medium">{{ policy.focusThresholdMs }} ms</dd>
            </div>
          </dl>
        </div>
        <div>
          <p class="mb-2 text-control font-medium">Waktu</p>
          <dl class="grid gap-y-2">
            <div class="flex flex-col gap-0.5">
              <dt class="text-control text-muted-foreground">
                Toleransi terlambat
              </dt>
              <dd class="font-medium">
                {{ policy.lateToleranceMinutes }} menit
              </dd>
            </div>
            <div class="flex flex-col gap-0.5">
              <dt class="text-control text-muted-foreground">
                Minimal sebelum kumpul
              </dt>
              <dd class="font-medium">{{ policy.minSubmitMinutes }} menit</dd>
            </div>
            <div class="flex flex-col gap-0.5">
              <dt class="text-control text-muted-foreground">
                Slot token berputar
              </dt>
              <dd class="font-medium">{{ policy.tokenSlotSeconds }} detik</dd>
            </div>
          </dl>
        </div>
        <div>
          <p class="mb-2 text-control font-medium">Soal</p>
          <dl class="grid gap-y-2">
            <div class="flex flex-col gap-0.5">
              <dt class="text-control text-muted-foreground">
                Acak urutan soal
              </dt>
              <dd class="font-medium">
                {{ policy.shuffleQuestions ? 'Ya' : 'Tidak' }}
              </dd>
            </div>
            <div class="flex flex-col gap-0.5">
              <dt class="text-control text-muted-foreground">
                Acak urutan pilihan
              </dt>
              <dd class="font-medium">
                {{ policy.shuffleChoices ? 'Ya' : 'Tidak' }}
              </dd>
            </div>
            <div class="flex flex-col gap-0.5">
              <dt class="text-control text-muted-foreground">
                Izinkan lewat web (SEB)
              </dt>
              <dd class="font-medium">
                {{ policy.allowWeb ? 'Ya' : 'Tidak' }}
              </dd>
            </div>
          </dl>
        </div>
      </div>
    </CardContent>
  </Card>
</template>
