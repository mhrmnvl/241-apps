<script setup lang="ts">
import type { LetterSigner } from '@/features/counseling/letter-settings/types'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import type { SemesterRef } from '@/features/counseling/references/types'
import type {
  ActivityItem,
  DispensationSubjectDraft,
  LetterSubjectKind,
  LetterType,
} from '../types'
import LetterDetailsFields from './LetterDetailsFields.vue'
import LetterMetaFields from './LetterMetaFields.vue'
import LetterSignersAndOptionsFields from './LetterSignersAndOptionsFields.vue'

defineProps<{
  isEditing: boolean
  letterType: LetterType
  subjectKind: LetterSubjectKind
  subjects: readonly DispensationSubjectDraft[]
  commitments: readonly string[]
  subjectsError?: string
  commitmentsError?: string
  formError?: string | null
  semesters: readonly SemesterRef[]
  signers: readonly LetterSigner[]
  activities: readonly ActivityItem[]
  canReadActivities: boolean
  secondaryError?: boolean
  submitting?: boolean
}>()

const emit = defineEmits<{
  submit: []
  cancel: []
  retrySecondary: []
  letterTypeChange: [type: LetterType]
  'update:subjectKind': [kind: LetterSubjectKind]
  'update:subjects': [subjects: DispensationSubjectDraft[]]
  'update:commitments': [commitments: string[]]
}>()
</script>

<template>
  <form
    class="space-y-6"
    @submit.prevent="emit('submit')"
  >
    <Alert
      v-if="secondaryError"
      variant="destructive"
      role="alert"
      data-testid="secondary-query-alert"
    >
      <AlertTitle>Sebagian data referensi gagal dimuat</AlertTitle>
      <AlertDescription class="flex items-center justify-between gap-2">
        <span>
          Opsi penandatangan, semester, kegiatan, atau data praisi belum
          lengkap.
        </span>
        <Button
          type="button"
          variant="outline"
          size="sm"
          @click="emit('retrySecondary')"
        >
          Muat Ulang
        </Button>
      </AlertDescription>
    </Alert>

    <Alert
      v-if="formError"
      variant="destructive"
      role="alert"
    >
      <AlertDescription>{{ formError }}</AlertDescription>
    </Alert>

    <LetterMetaFields
      :is-editing="isEditing"
      :letter-type="letterType"
      :subject-kind="subjectKind"
      :subjects="subjects"
      :subjects-error="subjectsError"
      :disabled="submitting"
      @letter-type-change="emit('letterTypeChange', $event)"
      @update:subject-kind="emit('update:subjectKind', $event)"
      @update:subjects="emit('update:subjects', $event)"
    />

    <div class="space-y-2 border-t pt-4">
      <h3 class="text-sm font-semibold">Rincian Terstruktur Surat</h3>
      <LetterDetailsFields
        :letter-type="letterType"
        :commitments="commitments"
        :commitments-error="commitmentsError"
        :disabled="submitting"
        @update:commitments="emit('update:commitments', $event)"
      />
    </div>

    <div class="space-y-2 border-t pt-4">
      <h3 class="text-sm font-semibold">Penandatangan &amp; Opsi Cetak</h3>
      <LetterSignersAndOptionsFields
        :semesters="semesters"
        :signers="signers"
        :activities="activities"
        :can-read-activities="canReadActivities"
        :disabled="submitting"
      />
    </div>

    <div class="flex justify-end gap-2 border-t pt-4">
      <Button
        type="button"
        variant="outline"
        :disabled="submitting"
        @click="emit('cancel')"
      >
        Batal
      </Button>
      <Button
        type="submit"
        data-testid="save-letter-button"
        :disabled="submitting"
      >
        {{ submitting ? 'Menyimpan...' : 'Simpan Draf Surat' }}
      </Button>
    </div>
  </form>
</template>
