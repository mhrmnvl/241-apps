import {
  readFailure,
  readServiceError,
} from '@mts241alikhlash/web-shared/utils/error-reader'
import { authApi, authService } from '@mts241alikhlash/platform/auth'
import { useMutation } from '@tanstack/vue-query'
import { computed, ref } from 'vue'
import { useRouter } from 'vue-router'
import { registerApplicant } from '../api/publicAuthApi'
import type { SignUpFormValues } from '../schemas/signUpSchema'

export function useSignUp(options: {
  onSuccess: () => void
  onEmailConflict: (message: string) => void
}) {
  const router = useRouter()
  const formError = ref<string | null>(null)

  const googleSignUpUrl = computed(() =>
    authApi.googleStartUrl(window.location.origin, 'signup'),
  )

  const mutation = useMutation({
    mutationFn: async (values: SignUpFormValues) => {
      formError.value = null
      await registerApplicant({
        fullName: values.fullName.trim(),
        email: values.email.trim(),
        password: values.password,
        passwordConfirm: values.passwordConfirm,
        admissionType: values.admissionType,
        targetGradeId: values.targetGradeId,
      })
      await authService.loginUser({
        login: values.email.trim(),
        password: values.password,
      })
    },
    onSuccess: async () => {
      options.onSuccess()
      await router.push({ name: 'applicant-form' })
    },
    onError: (err: unknown) => {
      if (readFailure(err).code === 'EMAIL_ALREADY_REGISTERED') {
        options.onEmailConflict(
          'Email ini sudah terdaftar. Silakan masuk dengan akun Anda.',
        )
        return
      }
      formError.value = readServiceError(
        err,
        'Pendaftaran akun gagal. Silakan periksa kembali data Anda.',
      )
    },
  })

  return {
    formError,
    googleSignUpUrl,
    isPending: mutation.isPending,
    submitSignUp: mutation.mutateAsync,
  }
}
