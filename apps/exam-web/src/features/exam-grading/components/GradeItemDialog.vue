<script setup lang="ts">
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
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
import { Input } from '@mts241alikhlash/ui/input'
import { useGradeItemForm } from '../composables/useGradeItemForm'
import type { GradingItem } from '../types'
import GradeItemOptionsList from './GradeItemOptionsList.vue'

const props = defineProps<{
  open: boolean
  sessionId: string
  item: GradingItem | null
  canGrade: boolean
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  graded: [item: GradingItem]
}>()

const {
  correcting,
  isSubmitting,
  saveError,
  answer,
  hasAnswer,
  options,
  gradable,
  onSubmit,
} = useGradeItemForm(props, {
  onGraded: (graded) => emit('graded', graded),
  onClose: () => emit('update:open', false),
})
</script>

<template>
  <Dialog
    :open="open"
    @update:open="(value) => !isSubmitting && emit('update:open', value)"
  >
    <DialogContent
      size="xl"
      @open-auto-focus.prevent
    >
      <DialogHeader standard>
        <DialogTitle>
          {{ item ? `Soal ${item.number}` : 'Detail Soal' }}
        </DialogTitle>
        <DialogDescription>
          Soal lengkap, jawaban siswa, dan penilaian.
        </DialogDescription>
      </DialogHeader>
      <DialogBody
        v-if="item"
        class="space-y-3"
      >
        <Alert
          v-if="saveError"
          variant="destructive"
        >
          <AlertDescription>{{ saveError }}</AlertDescription>
        </Alert>

        <GradeItemOptionsList
          :item="item"
          :options="options"
          :answer="answer"
          :has-answer="hasAnswer"
          :gradable="gradable"
        />

        <form
          v-if="gradable"
          id="grade-item-form"
          class="grid gap-3 sm:grid-cols-[8rem_1fr]"
          @submit.prevent="onSubmit"
        >
          <FloatingField
            v-slot="{ value, handleChange }"
            name="score"
            label="Poin"
            required
          >
            <div class="content-start">
              <FormControl>
                <Input
                  :model-value="value == null ? '' : String(value)"
                  type="text"
                  inputmode="numeric"
                  :maxlength="String(Math.ceil(item.points)).length"
                  @update:model-value="
                    (next) =>
                      handleChange(
                        String(next).replace(/\D/g, '') === ''
                          ? undefined
                          : Number(String(next).replace(/\D/g, '')),
                      )
                  "
                />
              </FormControl>
            </div>
          </FloatingField>
          <FloatingField
            v-slot="{ componentField }"
            name="note"
            :label="correcting ? 'Alasan koreksi' : 'Catatan'"
            :required="correcting"
          >
            <div class="content-start">
              <FormControl>
                <Input
                  v-bind="componentField"
                  maxlength="500"
                />
              </FormControl>
            </div>
          </FloatingField>
        </form>
      </DialogBody>
      <DialogFooter
        v-if="gradable"
        standard
        class="justify-between"
      >
        <Button
          type="button"
          variant="outline"
          :disabled="isSubmitting"
          @click="emit('update:open', false)"
        >
          Batal
        </Button>
        <Button
          type="submit"
          form="grade-item-form"
          :disabled="isSubmitting"
        >
          {{ isSubmitting ? 'Menyimpan…' : 'Simpan' }}
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
