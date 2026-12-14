<script setup lang="ts">
import { Pencil } from '@lucide/vue'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { gradeText } from '@mts241alikhlash/web-shared/utils/grade'
import type { Semester } from '@/features/academic/semester'
import type { Classroom } from '../types'

defineProps<{
  currentClassroom: Classroom | null
  activeSemester: Semester | null
  canEdit: boolean
}>()

const emit = defineEmits<{
  manage: []
}>()
</script>

<template>
  <Card gap="none">
    <CardHeader standard>
      <CardTitle size="md">Informasi Kelas</CardTitle>
      <Button
        v-if="canEdit"
        type="button"
        variant="outline"
        size="sm"
        @click="emit('manage')"
      >
        <Pencil class="size-3.5" />
        Edit
      </Button>
    </CardHeader>
    <CardContent
      variant="standard"
      class="space-y-3"
    >
      <div class="grid grid-cols-1 gap-x-6 gap-y-2 sm:grid-cols-2">
        <div class="flex items-center justify-between gap-2">
          <span class="text-muted-foreground">Nama</span>
          <span class="text-right font-medium">
            {{ currentClassroom?.displayName ?? '-' }}
          </span>
        </div>
        <div class="flex items-center justify-between gap-2">
          <span class="text-muted-foreground">Alias</span>
          <span class="text-right font-medium">
            {{ currentClassroom?.name || '-' }}
          </span>
        </div>
        <div class="flex items-center justify-between gap-2">
          <span class="text-muted-foreground">Tingkat</span>
          <Badge variant="outline">
            {{ gradeText(currentClassroom?.grade.name) }}
          </Badge>
        </div>
        <div class="flex items-center justify-between gap-2">
          <span class="text-muted-foreground">Kapasitas</span>
          <span class="text-right font-medium">
            {{ currentClassroom?.capacity ?? '-' }}
          </span>
        </div>
        <div class="flex items-center justify-between gap-2">
          <span class="text-muted-foreground">Tahun Ajaran</span>
          <span class="text-right font-medium">
            {{ currentClassroom?.academicYear.name ?? '-' }}
          </span>
        </div>
        <div class="flex items-center justify-between gap-2">
          <span class="text-muted-foreground">Semester</span>
          <span class="text-right font-medium">
            {{
              activeSemester?.type.name === 'ODD'
                ? 'Ganjil'
                : activeSemester?.type.name === 'EVEN'
                  ? 'Genap'
                  : '-'
            }}
          </span>
        </div>
        <div class="flex items-center justify-between gap-2">
          <span class="text-muted-foreground">Status</span>
          <Badge
            :variant="currentClassroom?.isActive ? 'default' : 'secondary'"
          >
            {{ currentClassroom?.isActive ? 'Aktif' : 'Nonaktif' }}
          </Badge>
        </div>
      </div>
    </CardContent>
  </Card>
</template>
