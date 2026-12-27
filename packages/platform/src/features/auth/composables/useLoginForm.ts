import { ref } from 'vue'
import { toTypedSchema } from '@mts241alikhlash/ui/form'
import { useForm } from '@mts241alikhlash/ui/form'
import * as z from 'zod'
import { useRoute, useRouter } from 'vue-router'
import { authConfig } from '../config'
import { authService } from '../services/authService'
import { signInTarget } from '../services/ssoService'

export type LoginSubmit = (credentials: {
  login: string
  password: string
}) => Promise<void>

export function useLoginForm(submit?: LoginSubmit) {
  const route = useRoute()
  const router = useRouter()

  const isSubmitting = ref(false)
  const errorMessage = ref<string | null>(null)

  const formSchema = toTypedSchema(
    z.object({
      login: z
        .string()
        .trim()
        .min(1, `${authConfig.value.usernameLabel} wajib diisi.`),
      password: z.string().min(1, 'Kata sandi wajib diisi.'),
    }),
  )

  const form = useForm({
    validationSchema: formSchema,
    initialValues: {
      login: '',
      password: '',
    },
  })

  const onSubmit = form.handleSubmit(async (values) => {
    isSubmitting.value = true
    errorMessage.value = null

    try {
      const credentials = {
        login: values.login,
        password: values.password,
      }
      if (submit) {
        await submit(credentials)
      } else {
        await authService.loginUser(credentials)
        await router.push(signInTarget(route.query))
      }
    } catch (error) {
      errorMessage.value =
        error instanceof Error
          ? error.message
          : 'Login gagal. Silakan coba lagi.'
    } finally {
      isSubmitting.value = false
    }
  })

  return {
    form,
    isSubmitting,
    errorMessage,
    onSubmit,
  }
}
