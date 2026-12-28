<script setup lang="ts">
import { computed, type Component } from 'vue'
import { RouterLink } from 'vue-router'
import { BookOpen, PencilLine, School, Send } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { Card, CardContent } from '@mts241alikhlash/ui/card'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import type { MyEmployeeDashboard } from '../types'
import EmployeeHomeroomCard from './EmployeeHomeroomCard.vue'
import EmployeeUngradedCard from './EmployeeUngradedCard.vue'

interface EmployeeKpiItem {
  key: string
  label: string
  value: string
  icon: Component
  iconClass: string
  routeName?: string
}

const props = defineProps<{
  data: MyEmployeeDashboard
  semesterId?: string
  loading?: boolean
}>()

const { can } = useRoleGuard()
const canOpenTeaching = computed(() => can('teaching-assignments.read'))
const hasHomeroom = computed(() => props.data.supervisedClassrooms.length > 0)

const kpis = computed<EmployeeKpiItem[]>(() => {
  const teachingRoute = canOpenTeaching.value ? 'teaching-directory' : undefined
  return [
    {
      key: 'classrooms',
      label: 'Kelas Diampu',
      value:
        props.data.load.classroomCount > 0
          ? `${props.data.load.classroomCount} kelas`
          : '-',
      icon: School,
      iconClass: 'bg-info-soft text-info',
      routeName: teachingRoute,
    },
    {
      key: 'subjects',
      label: 'Mata Pelajaran',
      value:
        props.data.load.subjectCount > 0
          ? `${props.data.load.subjectCount} mapel`
          : '-',
      icon: BookOpen,
      iconClass: 'bg-primary/10 text-primary',
      routeName: teachingRoute,
    },
    {
      key: 'ungraded',
      label: 'Belum Dinilai',
      value:
        props.data.ungradedTotal > 0
          ? `${props.data.ungradedTotal} penilaian`
          : '0',
      icon: PencilLine,
      iconClass:
        props.data.ungradedTotal > 0
          ? 'bg-warning-soft text-warning'
          : 'bg-success-soft text-success',
      routeName: teachingRoute,
    },
    {
      key: 'unsubmitted',
      label: 'Belum Dikirim',
      value:
        props.data.unsubmittedCount > 0
          ? `${props.data.unsubmittedCount} kelas`
          : '0',
      icon: Send,
      iconClass:
        props.data.unsubmittedCount > 0
          ? 'bg-warning-soft text-warning'
          : 'bg-success-soft text-success',
      routeName: teachingRoute,
    },
  ]
})
</script>

<template>
  <div class="space-y-4">
    <div class="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
      <component
        :is="kpi.routeName ? RouterLink : 'div'"
        v-for="kpi in kpis"
        :key="kpi.key"
        v-bind="kpi.routeName ? { to: { name: kpi.routeName } } : {}"
        class="block"
      >
        <Card
          gap="none"
          class="h-full transition-colors"
          :class="kpi.routeName && 'hover:border-primary/40'"
        >
          <CardContent variant="standard">
            <div
              v-if="loading"
              class="space-y-1.5"
            >
              <Skeleton class="h-3.5 w-20" />
              <Skeleton class="h-6 w-16" />
            </div>
            <div
              v-else
              class="flex items-center justify-between gap-2"
            >
              <div class="min-w-0">
                <p class="text-[var(--text-label)] text-muted-foreground">
                  {{ kpi.label }}
                </p>
                <p class="mt-0.5 truncate text-base font-semibold tabular-nums">
                  {{ kpi.value }}
                </p>
              </div>
              <div
                class="flex size-8 shrink-0 items-center justify-center rounded-lg"
                :class="kpi.iconClass"
              >
                <component
                  :is="kpi.icon"
                  class="size-4"
                />
              </div>
            </div>
          </CardContent>
        </Card>
      </component>
    </div>

    <div
      v-if="hasHomeroom"
      class="grid gap-4 lg:grid-cols-3 lg:items-stretch"
    >
      <EmployeeUngradedCard
        class="lg:col-span-2"
        :assessments="data.ungradedAssessments"
        :ungraded-total="data.ungradedTotal"
        :loading="loading"
      />
      <EmployeeHomeroomCard
        class="lg:col-span-1"
        :classrooms="data.supervisedClassrooms"
        :semester-id="semesterId"
        :loading="loading"
      />
    </div>

    <EmployeeUngradedCard
      v-else
      :assessments="data.ungradedAssessments"
      :ungraded-total="data.ungradedTotal"
      :loading="loading"
    />
  </div>
</template>
