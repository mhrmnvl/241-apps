<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { todayWib } from '@mts241alikhlash/web-shared/utils/format'
import { computed, ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { BackButton } from '@mts241alikhlash/ui'
import { useForm } from '@mts241alikhlash/ui/form'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import LetterFormBody from '../components/LetterFormBody.vue'
import { useLetterForm } from '../composables/useLetterForm'
import { useLetterFormSync } from '../composables/useLetterFormSync'
import {
  createInitialLetterValues,
  resolvePrefillLetterType,
} from '../schemas/letterFormDefaults'
import {
  toCreateLetterInput,
  toUpdateLetterInput,
} from '../schemas/letterFormMappers'
import { letterFormSchema } from '../schemas/letterSchema'

const route = useRoute()
const router = useRouter()
const today = todayWib()
const letterId = computed(() => String(route.params.id ?? ''))

function queryParam(key: string): string {
  const val = route.query[key]
  return typeof val === 'string' ? val.trim() : ''
}

const formError = ref<string | null>(null)
const { handleSubmit, resetForm, values, setFieldValue, errors } = useForm({
  validationSchema: letterFormSchema,
  initialValues: createInitialLetterValues(today, {
    studentId: queryParam('studentId'),
    incidentId: queryParam('incidentId'),
    caseId: queryParam('caseId'),
    activityId: queryParam('activityId'),
    letterType: resolvePrefillLetterType(
      queryParam('letterType'),
      queryParam('activityId'),
    ),
  }),
})

const {
  isEditing,
  detail,
  detailPending,
  detailError,
  refetchDetail,
  settings,
  signers,
  semesters,
  studentContext,
  prefillIncident,
  prefillCase,
  prefillActivity,
  activities,
  canReadActivities,
  secondaryError,
  refetchSecondary,
  createMutation,
  updateMutation,
} = useLetterForm(letterId, {
  studentId: () => values.studentId,
  incidentId: () => queryParam('incidentId'),
  caseId: () => queryParam('caseId'),
  activityId: () => queryParam('activityId'),
})

const { applyLetterTypeDefaults } = useLetterFormSync({
  today,
  isEditing,
  values,
  setFieldValue,
  resetForm,
  detail,
  settings,
  semesters,
  studentContext,
  prefillIncident,
  prefillCase,
  prefillActivity,
})

useBreadcrumbs(() => [
  { title: 'Surat Internal', href: '/letters' },
  { title: isEditing.value ? 'Ubah Draf Surat' : 'Buat Surat Internal' },
])

const isNonDraftEdit = computed(
  () =>
    isEditing.value && detail.value !== null && detail.value.status !== 'DRAFT',
)

const submitting = computed(
  () => createMutation.isPending.value || updateMutation.isPending.value,
)

function goBack() {
  void router.push(
    isEditing.value && letterId.value
      ? `/letters/${letterId.value}`
      : '/letters',
  )
}

const onSubmit = handleSubmit(async (form) => {
  formError.value = null
  try {
    if (isEditing.value && detail.value) {
      const updated = await updateMutation.mutateAsync({
        id: detail.value.id,
        data: toUpdateLetterInput(form),
      })
      await router.push(`/letters/${updated.id}`)
      return
    }
    const created = await createMutation.mutateAsync(toCreateLetterInput(form))
    await router.push(`/letters/${created.id}`)
  } catch (err: unknown) {
    formError.value = readServiceError(err, 'Gagal menyimpan draf surat.')
  }
})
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
            label="Kembali"
            @click="goBack"
          />
          <CardTitle size="lg">
            {{ isEditing ? 'Ubah Draf Surat Internal' : 'Buat Surat Internal' }}
          </CardTitle>
        </div>
      </CardHeader>

      <CardContent
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto px-4 pt-2 pb-4"
      >
        <Alert
          v-if="isEditing && detailError"
          variant="destructive"
          role="alert"
        >
          <AlertTitle>Gagal memuat data draf surat</AlertTitle>
          <AlertDescription class="flex items-center justify-between gap-2">
            <span>Surat tidak ditemukan atau gagal diambil.</span>
            <Button
              type="button"
              variant="outline"
              @click="() => void refetchDetail()"
            >
              Muat Ulang
            </Button>
          </AlertDescription>
        </Alert>

        <Skeleton
          v-else-if="isEditing && detailPending"
          class="h-72 w-full rounded-lg"
        />

        <Alert
          v-else-if="isNonDraftEdit"
          variant="destructive"
          role="alert"
        >
          <AlertTitle>Surat tidak berstatus draf</AlertTitle>
          <AlertDescription>
            Hanya surat berstatus draf yang dapat diubah.
          </AlertDescription>
        </Alert>

        <LetterFormBody
          v-else
          :is-editing="isEditing"
          :letter-type="values.letterType"
          :subject-kind="values.subjectKind"
          :subjects="values.subjects"
          :commitments="values.commitments"
          :subjects-error="errors.subjects"
          :commitments-error="errors.commitments"
          :form-error="formError"
          :semesters="semesters"
          :signers="signers"
          :activities="activities"
          :can-read-activities="canReadActivities"
          :secondary-error="secondaryError"
          :submitting="submitting"
          @submit="onSubmit"
          @cancel="goBack"
          @retry-secondary="refetchSecondary"
          @letter-type-change="applyLetterTypeDefaults"
          @update:subject-kind="setFieldValue('subjectKind', $event)"
          @update:subjects="setFieldValue('subjects', $event)"
          @update:commitments="setFieldValue('commitments', $event)"
        />
      </CardContent>
      <CardFooter plain />
    </Card>
  </div>
</template>
