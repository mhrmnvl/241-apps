<script setup lang="ts">
import { computed } from 'vue'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Checkbox } from '@mts241alikhlash/ui/checkbox'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { TableCell, TableRow } from '@mts241alikhlash/ui/table'
import { scoreStanding } from '../logic/scoreStanding'
import type {
  PromotionAction,
  PromotionClassroom,
  PromotionRecommendationItem,
  PromotionStudentDecision,
} from '../types'

const props = defineProps<{
  row: PromotionRecommendationItem
  decision?: PromotionStudentDecision
  selected: boolean
  targetOptions: PromotionClassroom[]
  passingScore?: number
}>()

const emit = defineEmits<{
  toggleSelect: []
  setTargetClassroom: [classroomId: string]
  setDecision: [action: string]
}>()

const standing = computed(() =>
  scoreStanding(props.row.averageScore, props.passingScore),
)
const isDeclined = computed(() => props.decision?.approved === false)
const chosenTarget = computed(() => props.decision?.targetClassroomId ?? '')
const decisionValue = computed<PromotionAction>(() =>
  isDeclined.value ? 'REPEAT' : 'PROMOTE',
)
const fallbackTargetLabel = computed(() =>
  isDeclined.value
    ? `Tinggal (${props.row.sourceClassroomName})`
    : (props.row.targetClassroomName ?? '-'),
)
</script>

<template>
  <TableRow
    class="transition-colors hover:bg-muted/30"
    :class="{ 'bg-destructive-soft': isDeclined }"
  >
    <TableCell class="px-3">
      <Checkbox
        :model-value="selected"
        @update:model-value="emit('toggleSelect')"
      />
    </TableCell>
    <TableCell class="py-2 text-center text-xs text-foreground">
      {{ row.nis }}
    </TableCell>
    <TableCell class="py-2">
      <div class="text-xs font-semibold text-foreground">
        {{ row.studentName }}
      </div>
      <div
        v-if="decision?.declineReason"
        class="mt-0.5 text-xs italic text-destructive"
      >
        Alasan: {{ decision.declineReason }}
      </div>
    </TableCell>
    <TableCell class="py-2 text-center">
      <span
        class="text-xs font-semibold"
        :class="{
          'text-success': standing === 'at-or-above',
          'text-warning': standing === 'below',
          'text-muted-foreground': standing === 'unknown',
        }"
      >
        {{ row.averageScore == null ? '-' : row.averageScore.toFixed(1) }}
      </span>
    </TableCell>
    <TableCell class="py-2 text-center">
      <Badge
        :variant="
          row.recommendedAction === 'PROMOTE' ? 'success' : 'destructive'
        "
      >
        {{
          row.recommendedAction === 'PROMOTE' ? 'Naik Kelas' : 'Tinggal Kelas'
        }}
      </Badge>
    </TableCell>
    <TableCell class="py-2 text-center text-xs text-foreground">
      {{ row.sourceClassroomName }}
    </TableCell>
    <TableCell class="py-2 text-center">
      <Select
        v-if="targetOptions.length > 0"
        :model-value="chosenTarget"
        @update:model-value="emit('setTargetClassroom', String($event))"
      >
        <SelectTrigger
          size="sm"
          class="mx-auto w-20 justify-center px-2 text-center"
          :class="chosenTarget ? '' : 'border-destructive text-destructive'"
        >
          <SelectValue placeholder="Pilih kelas" />
        </SelectTrigger>
        <SelectContent>
          <SelectItem
            v-for="option in targetOptions"
            :key="option.id"
            :value="option.id"
            class="text-xs"
          >
            {{ option.code }}
          </SelectItem>
        </SelectContent>
      </Select>
      <Badge
        v-else
        :variant="isDeclined ? 'destructive' : 'secondary'"
      >
        {{ fallbackTargetLabel }}
      </Badge>
    </TableCell>
    <TableCell class="py-2 text-center">
      <Select
        :model-value="decisionValue"
        @update:model-value="emit('setDecision', String($event))"
      >
        <SelectTrigger
          size="sm"
          class="w-full"
          :class="isDeclined ? 'border-destructive/50 text-destructive' : ''"
        >
          <SelectValue />
        </SelectTrigger>
        <SelectContent>
          <SelectItem
            value="PROMOTE"
            class="text-xs"
          >
            Naik Kelas
          </SelectItem>
          <SelectItem
            value="REPEAT"
            class="text-xs"
          >
            Tinggal Kelas
          </SelectItem>
        </SelectContent>
      </Select>
    </TableCell>
  </TableRow>
</template>
