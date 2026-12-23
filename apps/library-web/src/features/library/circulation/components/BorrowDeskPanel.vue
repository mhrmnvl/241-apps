<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { ref, watch } from 'vue'
import { useForm } from '@mts241alikhlash/ui/form'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import type { BookCopy } from '@/features/library/catalog/types'
import type { BorrowerSearchItem } from '@/shared/api/referencesApi'
import { borrowDeskSchema } from '../schemas/circulationSchemas'
import type { BorrowCopyInput, BorrowerType } from '../types'
import BorrowerPickerFields from './BorrowerPickerFields.vue'
import CopyCodeLookupField from './CopyCodeLookupField.vue'

const props = defineProps<{
  borrowerType: BorrowerType
  borrowerSearch: string
  borrowers: readonly BorrowerSearchItem[]
  borrowersPending?: boolean
  submitting?: boolean
  errorMessage?: string | null
  lookupCopy: (code: string) => Promise<BookCopy | null>
}>()

const emit = defineEmits<{
  'update:borrowerType': [value: BorrowerType]
  'update:borrowerSearch': [value: string]
  submit: [payload: BorrowCopyInput]
}>()

const previewCopy = ref<BookCopy | null>(null)
const lookupError = ref<string | null>(null)
const checkingCopy = ref(false)

const { handleSubmit, values, setFieldValue, resetForm } = useForm({
  validationSchema: borrowDeskSchema,
  initialValues: {
    borrowerType: props.borrowerType,
    borrowerUserId: '',
    copyCode: '',
    notes: '',
  },
})

watch(
  () => values.borrowerType,
  (next) => {
    if (next !== props.borrowerType) {
      emit('update:borrowerType', next)
      setFieldValue('borrowerUserId', '')
    }
  },
)

async function checkCopy() {
  lookupError.value = null
  previewCopy.value = null
  const code = values.copyCode.trim()
  if (!code) return
  checkingCopy.value = true
  try {
    previewCopy.value = await props.lookupCopy(code)
  } catch (error: unknown) {
    lookupError.value = readServiceError(error, 'Eksemplar tidak ditemukan.')
  } finally {
    checkingCopy.value = false
  }
}

const onSubmit = handleSubmit((form) => {
  emit('submit', {
    borrowerType: form.borrowerType,
    borrowerUserId: form.borrowerUserId,
    copyCode: form.copyCode.trim(),
    notes: form.notes.trim() || null,
  })
})

defineExpose({
  clearAfterSuccess: () => {
    previewCopy.value = null
    lookupError.value = null
    resetForm({
      values: {
        borrowerType: props.borrowerType,
        borrowerUserId: values.borrowerUserId,
        copyCode: '',
        notes: '',
      },
    })
  },
})
</script>

<template>
  <Card
    gap="none"
    class="shadow-none"
  >
    <CardHeader standard>
      <CardTitle size="md">Catat Peminjaman Buku</CardTitle>
    </CardHeader>
    <CardContent variant="standard">
      <form
        class="space-y-4"
        @submit.prevent="onSubmit"
      >
        <Alert
          v-if="errorMessage"
          variant="destructive"
          role="alert"
        >
          <AlertDescription>{{ errorMessage }}</AlertDescription>
        </Alert>

        <BorrowerPickerFields
          :borrower-search="borrowerSearch"
          :borrowers="borrowers"
          :borrowers-pending="borrowersPending"
          :disabled="submitting"
          @update:borrower-search="emit('update:borrowerSearch', $event)"
        />

        <CopyCodeLookupField
          :preview-copy="previewCopy"
          :lookup-error="lookupError"
          :checking="checkingCopy"
          :disabled="submitting"
          @check="() => void checkCopy()"
        />

        <FloatingField
          v-slot="{ componentField }"
          name="notes"
          label="Catatan (opsional)"
        >
          <FormControl>
            <Textarea
              v-bind="componentField"
              rows="2"
              :disabled="submitting"
            />
          </FormControl>
        </FloatingField>

        <div class="flex justify-end">
          <Button
            type="submit"
            :disabled="submitting"
          >
            {{ submitting ? 'Memproses...' : 'Catat Peminjaman' }}
          </Button>
        </div>
      </form>
    </CardContent>
  </Card>
</template>
