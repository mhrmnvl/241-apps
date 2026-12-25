<script setup lang="ts">
import { PageCard, SelectFilter, ServiceUnavailable } from '@mts241alikhlash/ui'
import { computed, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { UserCheck } from '@lucide/vue'
import {
  Empty,
  EmptyDescription,
  EmptyHeader,
  EmptyMedia,
  EmptyTitle,
} from '@mts241alikhlash/ui/empty'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import StudentPickerField from '@/features/counseling/references/components/StudentPickerField.vue'
import type { StudentSearchItem } from '@/features/counseling/references/types'
import { semesterFilterOptions } from '@/features/counseling/references/semesterFilterOptions'
import StudentGuidanceTabs from '../components/StudentGuidanceTabs.vue'
import StudentProfileSummaryCard from '../components/StudentProfileSummaryCard.vue'
import { useStudentProfile } from '../composables/useStudentProfile'

const route = useRoute()
const router = useRouter()
const selectedPickerId = ref('')
const studentId = computed(() =>
  typeof route.params.studentId === 'string' ? route.params.studentId : '',
)

const { semesterId, semesters, profile, isPending, isError, refetch } =
  useStudentProfile(studentId)

useBreadcrumbs(() =>
  studentId.value
    ? [
        { title: 'Profil Pembinaan', href: '/students' },
        { title: profile.value?.studentName ?? 'Detail Santri' },
      ]
    : [{ title: 'Profil Pembinaan' }],
)

watch(
  studentId,
  (nextId) => {
    if (!nextId) selectedPickerId.value = ''
  },
  { immediate: true },
)

function onPickStudent(student: StudentSearchItem | null) {
  if (!student) return
  selectedPickerId.value = ''
  void router.push(`/students/${student.id}`)
}
</script>

<template>
  <PageCard
    :title="
      studentId
        ? (profile?.studentName ?? 'Profil Pembinaan Santri')
        : 'Profil Pembinaan Santri'
    "
    :back-label="studentId ? 'Pilih Santri' : undefined"
    @back="() => void router.push('/students')"
  >
    <template #actions>
      <SelectFilter
        v-if="studentId"
        v-model="semesterId"
        label="Semester"
        :options="semesterFilterOptions(semesters)"
      />
    </template>

    <template v-if="!studentId">
      <StudentPickerField
        v-model="selectedPickerId"
        label="Pilih Santri"
        @select="onPickStudent"
      />
      <Empty>
        <EmptyHeader>
          <EmptyMedia variant="icon">
            <UserCheck aria-hidden="true" />
          </EmptyMedia>
          <EmptyTitle>Pilih Santri</EmptyTitle>
          <EmptyDescription>
            Cari nama atau NIS santri di atas untuk membuka profil pembinaan
            360°.
          </EmptyDescription>
        </EmptyHeader>
      </Empty>
    </template>

    <ServiceUnavailable
      v-else-if="isError"
      subject="Profil pembinaan santri"
      message="Data pembinaan santri tidak dapat diambil."
      :retry="() => void refetch()"
    />

    <div
      v-else-if="isPending"
      class="space-y-4"
    >
      <Skeleton class="h-24 w-full rounded-lg" />
      <Skeleton class="h-64 w-full rounded-lg" />
    </div>

    <template v-else-if="profile">
      <StudentProfileSummaryCard :profile="profile" />
      <StudentGuidanceTabs :profile="profile" />
    </template>
  </PageCard>
</template>
