<script setup lang="ts">
import { Settings } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { formatEntityName } from '@mts241alikhlash/web-shared/utils/utils'
import type { ClassroomStructure } from '../types'

const props = defineProps<{
  classroomSupervisorLabel: string
  classroomStructure: ClassroomStructure | null
  canManage: boolean
}>()

const emit = defineEmits<{
  manage: []
}>()

const OFFICER_FIELDS = [
  { label: 'Ketua Kelas', field: 'president' },
  { label: 'Wakil Ketua', field: 'vicePresident' },
  { label: 'Sekretaris', field: 'secretary' },
  { label: 'Bendahara', field: 'treasurer' },
] as const

function officerName(
  field: 'president' | 'vicePresident' | 'secretary' | 'treasurer',
): string {
  const officer = props.classroomStructure?.[field]
  if (!officer?.user?.profile.name) return ''
  return formatEntityName(officer.user.profile.name)
}
</script>

<template>
  <Card gap="none">
    <CardHeader standard>
      <CardTitle size="md">Struktur Kelas</CardTitle>
      <Button
        v-if="canManage"
        type="button"
        variant="outline"
        size="sm"
        @click="emit('manage')"
      >
        <Settings class="size-3.5" />
        Kelola
      </Button>
    </CardHeader>
    <CardContent
      variant="standard"
      class="space-y-3"
    >
      <div class="grid grid-cols-1 gap-x-6 gap-y-2 sm:grid-cols-2">
        <div
          class="col-span-1 mb-1 flex items-center justify-between gap-2 border-b pb-2 sm:col-span-2"
        >
          <span class="text-muted-foreground">Wali Kelas</span>
          <span class="text-right font-medium">
            {{
              classroomSupervisorLabel && classroomSupervisorLabel !== '-'
                ? formatEntityName(classroomSupervisorLabel)
                : '-'
            }}
          </span>
        </div>
        <div
          v-for="item in OFFICER_FIELDS"
          :key="item.field"
          class="flex items-center justify-between gap-2"
        >
          <span class="text-muted-foreground">{{ item.label }}</span>
          <span
            :class="[
              'text-right font-medium',
              officerName(item.field) ? '' : 'text-muted-foreground italic',
            ]"
          >
            {{ officerName(item.field) || 'Belum diatur' }}
          </span>
        </div>
      </div>
    </CardContent>
  </Card>
</template>
