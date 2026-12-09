<script setup lang="ts">
import { computed } from 'vue'
import { useRouter } from 'vue-router'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import type { StudentGuidanceProfile } from '../types'

const props = defineProps<{
  profile: StudentGuidanceProfile
}>()

const router = useRouter()
const { can } = useRoleGuard()

const canCreateIncident = computed(() => can('counseling-incidents.create'))
const canCreateCase = computed(() => can('counseling-cases.create'))
const canCreateLetter = computed(() => can('counseling-letters.create'))

function navigateWithStudent(path: string) {
  void router.push({ path, query: { studentId: props.profile.studentId } })
}
</script>

<template>
  <div class="space-y-4">
    <div class="flex flex-wrap items-start justify-between gap-3">
      <div class="space-y-1">
        <div class="flex flex-wrap items-center gap-2">
          <h2 class="text-lg font-semibold">{{ profile.studentName }}</h2>
          <Badge
            v-if="profile.activeWarningLevel"
            variant="destructive"
          >
            SP {{ profile.activeWarningLevel }} Aktif{{
              profile.activeAcademicYearLabel
                ? ` · ${profile.activeAcademicYearLabel}`
                : ''
            }}
          </Badge>
          <Badge
            v-else
            variant="secondary"
          >
            Tidak Ada SP Aktif
          </Badge>
        </div>
        <p class="text-sm text-muted-foreground tabular-nums">
          NIS {{ profile.studentNis ?? '-' }} · Kelas
          {{ profile.classroomName ?? '-' }}
        </p>
      </div>

      <div
        v-if="canCreateIncident || canCreateCase || canCreateLetter"
        class="flex flex-wrap items-center gap-2"
      >
        <Button
          v-if="canCreateIncident"
          type="button"
          variant="outline"
          size="sm"
          data-testid="quick-create-incident"
          @click="navigateWithStudent('/incidents')"
        >
          Catat Pelanggaran
        </Button>
        <Button
          v-if="canCreateCase"
          type="button"
          variant="outline"
          size="sm"
          data-testid="quick-create-case"
          @click="navigateWithStudent('/cases')"
        >
          Buka Kasus BK
        </Button>
        <Button
          v-if="canCreateLetter"
          type="button"
          variant="outline"
          size="sm"
          data-testid="quick-create-letter"
          @click="navigateWithStudent('/letters/create')"
        >
          Buat Surat
        </Button>
      </div>
    </div>

    <dl
      class="flex flex-wrap items-start justify-between gap-x-6 gap-y-2 rounded-md border bg-muted/30 px-4 py-2"
    >
      <div class="flex flex-col gap-0.5">
        <dt class="text-xs text-muted-foreground">Poin Semester</dt>
        <dd class="text-sm font-semibold tabular-nums">
          {{ profile.semesterPoints }}
        </dd>
      </div>
      <div class="flex flex-col gap-0.5">
        <dt class="text-xs text-muted-foreground">Poin Kumulatif</dt>
        <dd class="text-sm font-semibold tabular-nums">
          {{ profile.cumulativePoints }}
        </dd>
      </div>
      <div class="flex flex-col gap-0.5">
        <dt class="text-xs text-muted-foreground">Jumlah Pelanggaran</dt>
        <dd class="text-sm font-semibold tabular-nums">
          {{ profile.violationCount }}
        </dd>
      </div>
      <div class="flex flex-col gap-0.5">
        <dt class="text-xs text-muted-foreground">Jumlah Kesiangan</dt>
        <dd class="text-sm font-semibold tabular-nums">
          {{ profile.tardinessCount }}
        </dd>
      </div>
    </dl>
  </div>
</template>
