<script setup lang="ts">
import { RefreshCw } from '@lucide/vue'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Dialog,
  DialogBody,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from '@mts241alikhlash/ui/dialog'
import { toTypedSchema, useForm } from '@mts241alikhlash/ui/form'
import { computed, ref, watch } from 'vue'
import AdmissionPlacementFields from '../../shared/components/AdmissionPlacementFields.vue'
import { usePublicGrades } from '../../shared/composables/usePublicGrades'
import { useSignUp } from '../composables/useSignUp'
import { signUpSchema } from '../schemas/signUpSchema'
import SignUpAccountFields from './SignUpAccountFields.vue'

const props = defineProps<{ modelValue: boolean }>()
const emit = defineEmits<{ 'update:modelValue': [value: boolean] }>()

const gradesQuery = usePublicGrades()
const grades = computed(() => gradesQuery.data.value ?? [])
const emailError = ref<string | null>(null)

const { handleSubmit, resetForm } = useForm({
  validationSchema: toTypedSchema(signUpSchema),
  initialValues: {
    fullName: '',
    email: '',
    password: '',
    passwordConfirm: '',
    admissionType: 'NEW' as const,
    targetGradeId: '',
  },
})

const { formError, googleSignUpUrl, isPending, submitSignUp } = useSignUp({
  onSuccess: () => emit('update:modelValue', false),
  onEmailConflict: (message) => {
    emailError.value = message
  },
})

watch(
  () => props.modelValue,
  (open) => {
    if (open) {
      formError.value = null
      emailError.value = null
      resetForm()
    }
  },
)

const onSubmit = handleSubmit(async (values) => {
  emailError.value = null
  try {
    await submitSignUp(values)
  } catch {
    return
  }
})
</script>

<template>
  <Dialog
    :open="modelValue"
    @update:open="(value) => !isPending && emit('update:modelValue', value)"
  >
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>Daftar Akun PPDB</DialogTitle>
        <DialogDescription>
          Buat akun calon siswa untuk mengisi formulir pendaftaran online.
        </DialogDescription>
      </DialogHeader>

      <DialogBody class="space-y-4">
        <Alert
          v-if="gradesQuery.isError.value"
          variant="destructive"
        >
          <AlertDescription class="flex items-center justify-between gap-3">
            <span>Daftar tingkat kelas belum bisa dimuat.</span>
            <Button
              type="button"
              variant="outline"
              size="sm"
              @click="gradesQuery.refetch()"
            >
              <RefreshCw class="size-3.5" />
              Coba lagi
            </Button>
          </AlertDescription>
        </Alert>

        <Alert
          v-if="formError"
          variant="destructive"
        >
          <AlertDescription>{{ formError }}</AlertDescription>
        </Alert>

        <form
          class="space-y-4"
          novalidate
          @submit.prevent="onSubmit"
        >
          <SignUpAccountFields
            :disabled="isPending"
            :email-error="emailError"
            @clear-email-error="emailError = null"
          />
          <AdmissionPlacementFields
            :grades="grades"
            :disabled="isPending"
          />

          <Button
            type="submit"
            class="w-full"
            :disabled="isPending || gradesQuery.isError.value"
          >
            {{ isPending ? 'Mendaftarkan...' : 'Daftar Sekarang' }}
          </Button>

          <div class="relative py-1 text-center text-xs text-muted-foreground">
            <span class="bg-card px-2">atau</span>
          </div>

          <Button
            as="a"
            :href="googleSignUpUrl"
            variant="outline"
            class="w-full"
          >
            Daftar dengan Google
          </Button>
        </form>
      </DialogBody>
    </DialogContent>
  </Dialog>
</template>
