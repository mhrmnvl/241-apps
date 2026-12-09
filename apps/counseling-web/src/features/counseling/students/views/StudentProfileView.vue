<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { UserCheck } from '@lucide/vue'
import { BackButton } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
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
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import type { AcceptableValue } from '@mts241alikhlash/ui/select'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import StudentPickerField from '@/features/counseling/references/components/StudentPickerField.vue'
import type { StudentSearchItem } from '@/features/counseling/references/types'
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

function onSemesterChange(value: AcceptableValue) {
  semesterId.value = typeof value === 'string' ? value : 'ALL'
}
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <div class="flex min-w-0 items-center gap-3">
          <BackButton
            v-if="studentId"
            label="Pilih Santri"
            @click="() => void router.push('/students')"
          />
          <CardTitle
            size="lg"
            class="truncate"
          >
            {{
              studentId
                ? (profile?.studentName ?? 'Profil Pembinaan Santri')
                : 'Profil Pembinaan Santri'
            }}
          </CardTitle>
        </div>
        <Select
          v-if="studentId"
          :model-value="semesterId"
          @update:model-value="onSemesterChange"
        >
          <SelectTrigger
            aria-label="Filter semester profil"
            class="w-48"
          >
            <SelectValue placeholder="Semua semester" />
          </SelectTrigger>
          <SelectContent>
            <SelectItem value="ALL">Semua Semester</SelectItem>
            <SelectItem
              v-for="sem in semesters"
              :key="sem.id"
              :value="sem.id"
            >
              {{ sem.name }}{{ sem.isActive ? ' (Aktif)' : '' }}
            </SelectItem>
          </SelectContent>
        </Select>
      </CardHeader>

      <CardContent
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto px-4 pt-2 pb-4"
      >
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

        <Alert
          v-else-if="isError"
          variant="destructive"
          role="alert"
        >
          <AlertTitle>Gagal memuat profil pembinaan santri</AlertTitle>
          <AlertDescription class="flex items-center justify-between gap-2">
            <span>Data pembinaan santri tidak dapat diambil.</span>
            <Button
              type="button"
              variant="outline"
              @click="() => void refetch()"
            >
              Muat Ulang
            </Button>
          </AlertDescription>
        </Alert>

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
      </CardContent>
      <CardFooter plain />
    </Card>
  </div>
</template>
