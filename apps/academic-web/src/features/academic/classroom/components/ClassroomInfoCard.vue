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
    <CardContent variant="standard">
      <dl class="grid gap-x-6 gap-y-3 sm:grid-cols-2">
        <div>
          <dt class="text-muted-foreground">Nama</dt>
          <dd class="font-medium">
            {{ currentClassroom?.displayName ?? '-' }}
          </dd>
        </div>
        <div>
          <dt class="text-muted-foreground">Alias</dt>
          <dd class="font-medium">
            {{ currentClassroom?.name || '-' }}
          </dd>
        </div>
        <div>
          <dt class="text-muted-foreground">Tingkat</dt>
          <dd>
            <Badge variant="outline">
              {{ gradeText(currentClassroom?.grade.name) }}
            </Badge>
          </dd>
        </div>
        <div>
          <dt class="text-muted-foreground">Kapasitas</dt>
          <dd class="font-medium">
            {{ currentClassroom?.capacity ?? '-' }}
          </dd>
        </div>
        <div>
          <dt class="text-muted-foreground">Tahun Ajaran</dt>
          <dd class="font-medium">
            {{ currentClassroom?.academicYear.name ?? '-' }}
          </dd>
        </div>
        <div>
          <dt class="text-muted-foreground">Semester</dt>
          <dd class="font-medium">
            {{
              activeSemester?.type.name === 'ODD'
                ? 'Ganjil'
                : activeSemester?.type.name === 'EVEN'
                  ? 'Genap'
                  : '-'
            }}
          </dd>
        </div>
        <div>
          <dt class="text-muted-foreground">Status</dt>
          <dd>
            <Badge
              :variant="currentClassroom?.isActive ? 'default' : 'secondary'"
            >
              {{ currentClassroom?.isActive ? 'Aktif' : 'Nonaktif' }}
            </Badge>
          </dd>
        </div>
      </dl>
    </CardContent>
  </Card>
</template>
