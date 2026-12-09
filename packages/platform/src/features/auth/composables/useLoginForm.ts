import { ref } from 'vue'
import { toTypedSchema } from '@mts241alikhlash/ui/form'
import { useForm } from '@mts241alikhlash/ui/form'
import * as z from 'zod'
import { useRouter } from 'vue-router'
import { useAuthLogin } from './useAuthLogin'
import { authConfig } from '../config'

export type LoginSubmit = (credentials: {
  identifier: string
  password: string
}) => Promise<void>

export function useLoginForm(submit?: LoginSubmit) {
  const router = useRouter()
  const { loginUser } = useAuthLogin()

  const isSubmitting = ref(false)
  const errorMessage = ref<string | null>(null)

  const formSchema = toTypedSchema(
    z.object({
      identifier: z
        .string()
        .min(1, `${authConfig.value.identifierLabel} wajib diisi.`),
      password: z.string().min(1, 'Password wajib diisi.'),
    }),
  )

  const form = useForm({
    validationSchema: formSchema,
    initialValues: {
      identifier: '',
      password: '',
    },
  })

  const onSubmit = form.handleSubmit(async (values) => {
    isSubmitting.value = true
    errorMessage.value = null

    try {
      const credentials = {
        identifier: values.identifier.trim(),
        password: values.password,
      }
      if (submit) {
        await submit(credentials)
      } else {
        await loginUser(credentials)
        await router.push(authConfig.value.homeRoute)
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
