<script setup lang="ts">
import {
  formatDate,
  formatTime,
} from '@mts241alikhlash/web-shared/utils/format'
import { RouterLink } from 'vue-router'
import { Link2, ShieldAlert } from '@lucide/vue'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import {
  Empty,
  EmptyDescription,
  EmptyHeader,
  EmptyMedia,
  EmptyTitle,
} from '@mts241alikhlash/ui/empty'
import {
  ETHICS_SEVERITY_LABELS,
  ETHICS_SEVERITY_VARIANTS,
  INCIDENT_KIND_LABELS,
  INCIDENT_STATUS_LABELS,
  INCIDENT_STATUS_VARIANTS,
} from '@/shared/labels'
import type { LinkedCaseIncident } from '../types'

defineProps<{
  incidents: readonly LinkedCaseIncident[]
  canUpdate: boolean
}>()

const emit = defineEmits<{
  manageIncidents: []
}>()
</script>

<template>
  <Card
    gap="none"
    class="shadow-none"
  >
    <CardHeader standard>
      <CardTitle size="md">
        Insiden Terkait ({{ incidents.length }})
      </CardTitle>
      <Button
        v-if="canUpdate"
        type="button"
        variant="outline"
        size="sm"
        data-testid="manage-case-incidents"
        @click="emit('manageIncidents')"
      >
        <Link2 aria-hidden="true" />
        Kelola Insiden
      </Button>
    </CardHeader>
    <CardContent variant="standard">
      <Empty v-if="incidents.length === 0">
        <EmptyHeader>
          <EmptyMedia variant="icon">
            <ShieldAlert aria-hidden="true" />
          </EmptyMedia>
          <EmptyTitle>Belum ada insiden tertaut</EmptyTitle>
          <EmptyDescription>
            Tautkan catatan pelanggaran atau kesiangan yang relevan ke kasus
            ini.
          </EmptyDescription>
        </EmptyHeader>
      </Empty>

      <div
        v-else
        class="space-y-3"
      >
        <RouterLink
          v-for="item in incidents"
          :key="item.id"
          :to="`/incidents/${item.id}`"
          class="flex flex-wrap items-start justify-between gap-3 rounded-md border p-3 transition-colors hover:bg-muted/30"
        >
          <div class="min-w-0 space-y-1">
            <div class="flex flex-wrap items-center gap-2">
              <span class="text-sm font-medium">{{ item.summary }}</span>
              <Badge variant="outline">
                {{ INCIDENT_KIND_LABELS[item.kind] }}
              </Badge>
              <Badge :variant="ETHICS_SEVERITY_VARIANTS[item.severity]">
                {{ ETHICS_SEVERITY_LABELS[item.severity] }}
              </Badge>
            </div>
            <p class="text-xs text-muted-foreground tabular-nums">
              {{ formatDate(item.occurredOn) }}
              {{
                item.occurredTime
                  ? `· ${formatTime(item.occurredTime)} WIB`
                  : ''
              }}
              · {{ item.points }} poin
              {{ item.ethicsRuleCode ? `· ${item.ethicsRuleCode}` : '' }}
            </p>
          </div>

          <Badge :variant="INCIDENT_STATUS_VARIANTS[item.status]">
            {{ INCIDENT_STATUS_LABELS[item.status] }}
          </Badge>
        </RouterLink>
      </div>
    </CardContent>
  </Card>
</template>
