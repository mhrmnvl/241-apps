<script setup lang="ts">
import { computed } from 'vue'
import { Minus, TrendingDown, TrendingUp, Users } from '@lucide/vue'
import { Progress } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Card, CardContent } from '@mts241alikhlash/ui/card'
import type { AttendanceRecapItem } from '../types'

const props = defineProps<{
  recapItems: AttendanceRecapItem[]
  classPercentage: number
  monthDelta: number | null
  loading?: boolean
}>()

const totalStudents = computed(() => props.recapItems.length)
const totalAbsent = computed(() =>
  props.recapItems.reduce((sum, item) => sum + item.ABSENT, 0),
)
const deltaIcon = computed(() => {
  if (props.monthDelta === null || props.monthDelta === 0) return Minus
  return props.monthDelta > 0 ? TrendingUp : TrendingDown
})
const deltaVariant = computed<'secondary' | 'success' | 'destructive'>(() => {
  if (props.monthDelta === null || props.monthDelta === 0) return 'secondary'
  return props.monthDelta > 0 ? 'success' : 'destructive'
})
</script>

<template>
  <div class="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
    <Card class="shadow-none">
      <CardContent variant="standard">
        <div class="flex items-start gap-3">
          <div
            class="flex size-9 shrink-0 items-center justify-center rounded-lg bg-primary/10"
          >
            <Users class="size-4 text-primary" />
          </div>
          <div>
            <p class="text-xs font-medium text-muted-foreground">Total Siswa</p>
            <p class="text-2xl font-semibold">{{ totalStudents }}</p>
          </div>
        </div>
      </CardContent>
    </Card>

    <Card class="shadow-none">
      <CardContent variant="standard">
        <div class="flex items-start justify-between gap-3">
          <div class="min-w-0 flex-1">
            <div class="flex items-center gap-2">
              <p class="text-xs font-medium text-muted-foreground">
                Rata-rata Kehadiran
              </p>
              <Badge
                v-if="monthDelta !== null"
                :variant="deltaVariant"
              >
                <component :is="deltaIcon" />
                {{ monthDelta > 0 ? '+' : '' }}{{ monthDelta }}%
              </Badge>
            </div>
            <p class="mt-1 text-2xl font-semibold">{{ classPercentage }}%</p>
            <Progress
              :model-value="classPercentage"
              class="mt-2 h-1.5"
            />
          </div>
        </div>
      </CardContent>
    </Card>

    <Card class="shadow-none">
      <CardContent variant="standard">
        <div class="flex items-start gap-3">
          <div
            class="flex size-9 shrink-0 items-center justify-center rounded-lg bg-destructive-soft"
          >
            <Users class="size-4 text-destructive" />
          </div>
          <div>
            <p class="text-xs font-medium text-muted-foreground">
              Total Alpha (Bulan Ini)
            </p>
            <p class="text-2xl font-semibold">{{ totalAbsent }}</p>
          </div>
        </div>
      </CardContent>
    </Card>
  </div>
</template>
