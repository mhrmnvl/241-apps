<script setup lang="ts">
import { todayWib } from '@mts241alikhlash/web-shared/utils/format'
import { computed, watch } from 'vue'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Dialog,
  DialogBody,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@mts241alikhlash/ui/dialog'
import { useForm } from '@mts241alikhlash/ui/form'
import type { LetterCategoryWithSequence } from '@/features/correspondence/templates/types'
import { reserveNumberSchema } from '../schemas/outgoingSchemas'
import type { OutgoingLetter, ReserveOutgoingLetterPayload } from '../types'
import ReservedNumberSuccessBody from './ReservedNumberSuccessBody.vue'
import ReserveNumberFields from './ReserveNumberFields.vue'

const props = defineProps<{
  open: boolean
  categories: LetterCategoryWithSequence[]
  defaultCity: string
  submitting?: boolean
  errorMessage?: string | null
  reservedLetter?: OutgoingLetter | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [payload: ReserveOutgoingLetterPayload]
  openEditor: [id: string]
}>()

const activeCategories = computed(() =>
  props.categories.filter((cat) => cat.isActive),
)

const { handleSubmit, resetForm, values, setFieldValue } = useForm({
  validationSchema: reserveNumberSchema,
  initialValues: {
    categoryId: '',
    letterDate: todayWib(),
    city: props.defaultCity || 'Bandung',
    subject: '',
    recipientSummary: '',
    notes: '',
  },
})

watch(
  () => props.open,
  (isOpen) => {
    if (!isOpen) return
    resetForm({
      values: {
        categoryId: activeCategories.value[0]?.id ?? '',
        letterDate: todayWib(),
        city: props.defaultCity || 'Bandung',
        subject: '',
        recipientSummary: '',
        notes: '',
      },
    })
  },
  { immediate: true },
)

const onSubmit = handleSubmit((form) => {
  emit('submit', {
    categoryId: form.categoryId,
    mode: 'RESERVED_ONLY',
    letterDate: form.letterDate,
    city: form.city.trim(),
    subject: form.subject.trim() || undefined,
    recipientSummary: form.recipientSummary.trim() || null,
    notes: form.notes.trim() || null,
  })
})
</script>

<template>
  <Dialog
    :open="open"
    @update:open="(value) => !submitting && emit('update:open', value)"
  >
    <DialogContent
      size="md"
      data-testid="reserve-number-dialog"
    >
      <DialogHeader standard>
        <DialogTitle>Reservasi Nomor Surat</DialogTitle>
        <DialogDescription>
          Pesan nomor surat keluar baru secara atomik sebelum redaksi surat
          diselesaikan.
        </DialogDescription>
      </DialogHeader>

      <ReservedNumberSuccessBody
        v-if="reservedLetter"
        :reserved-letter="reservedLetter"
        @close="emit('update:open', false)"
        @open-editor="emit('openEditor', $event)"
      />

      <form
        v-else
        class="flex min-h-0 flex-1 flex-col"
        @submit.prevent="onSubmit"
      >
        <DialogBody class="space-y-3">
          <Alert
            v-if="errorMessage"
            variant="destructive"
            role="alert"
          >
            <AlertDescription>{{ errorMessage }}</AlertDescription>
          </Alert>

          <ReserveNumberFields
            :active-categories="activeCategories"
            :letter-date="values.letterDate"
            :disabled="submitting"
            @update:category-id="setFieldValue('categoryId', $event)"
            @update:letter-date="setFieldValue('letterDate', $event)"
          />
        </DialogBody>

        <DialogFooter
          standard
          class="justify-between"
        >
          <Button
            type="button"
            variant="outline"
            :disabled="submitting"
            @click="emit('update:open', false)"
          >
            Batal
          </Button>
          <Button
            type="submit"
            :disabled="submitting"
          >
            {{ submitting ? 'Memesan...' : 'Pesan Nomor' }}
          </Button>
        </DialogFooter>
      </form>
    </DialogContent>
  </Dialog>
</template>
