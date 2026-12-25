<script setup lang="ts">
import { ref } from 'vue'
import { authConfig } from '../config'
import { useRouter } from 'vue-router'
import { useForm } from '@mts241alikhlash/ui/form'
import { toTypedSchema } from '@mts241alikhlash/ui/form'
import * as z from 'zod'
import { authApi } from '../api/authApi'
import { Button } from '@mts241alikhlash/ui/button'
import { Input } from '@mts241alikhlash/ui/input'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { toast } from 'vue-sonner'
import AuthLogo from '../components/AuthLogo.vue'
import LoginHero from '../components/LoginHero.vue'
import { AlertCircle, CheckCircle2, ArrowLeft, Loader2 } from '@lucide/vue'
import { notifyError } from '@mts241alikhlash/web-shared/utils/notify-error'

const router = useRouter()
const isSubmitting = ref(false)
const successMessage = ref<string | null>(null)
const debugToken = ref<string | null>(null)

const formSchema = toTypedSchema(
  z.object({
    login: z
      .string()
      .trim()
      .min(1, `${authConfig.value.usernameLabel} wajib diisi.`),
  }),
)

const { handleSubmit } = useForm({
  validationSchema: formSchema,
  initialValues: {
    login: '',
  },
})

const onSubmit = handleSubmit(async (values) => {
  isSubmitting.value = true
  successMessage.value = null
  debugToken.value = null
  try {
    const res = await authApi.forgotPassword({ login: values.login })
    const msg = res.data?.message
    successMessage.value = Array.isArray(msg)
      ? msg.join(', ')
      : (msg ?? 'Instruksi atur ulang kata sandi telah dikirim ke email Anda.')
    if (res.data && 'debugToken' in res.data) {
      debugToken.value =
        (res.data as { debugToken?: string }).debugToken ?? null
    }
    toast.success('Permintaan atur ulang kata sandi berhasil diajukan')
  } catch (error) {
    notifyError(error, 'Gagal mengajukan atur ulang kata sandi.')
  } finally {
    isSubmitting.value = false
  }
})
</script>

<template>
  <div class="grid min-h-svh lg:grid-cols-2">
    <div class="flex flex-col gap-4 bg-muted/50 p-6 md:p-10">
      <div class="hidden justify-center gap-2 lg:flex lg:justify-start">
        <router-link
          to="/login"
          class="flex items-center gap-3 font-semibold text-lg tracking-tight"
        >
          <AuthLogo size="sm" />
          <span>{{ authConfig.appTitle }}</span>
        </router-link>
      </div>
      <div class="flex flex-1 flex-col items-center justify-center gap-6">
        <div class="flex flex-col items-center gap-3 lg:hidden">
          <AuthLogo size="md" />
          <h1 class="text-xl font-semibold tracking-tight">
            {{ authConfig.appTitle }}
          </h1>
        </div>
        <div
          class="w-full max-w-sm rounded-xl border bg-card p-8 shadow-lg [--ff-label-bg:var(--card)]"
        >
          <div
            v-if="successMessage"
            class="space-y-6"
          >
            <div class="flex flex-col items-center gap-2 text-center">
              <div
                class="w-12 h-12 rounded-full bg-success/10 flex items-center justify-center text-success mb-2"
              >
                <CheckCircle2 class="size-6" />
              </div>
              <h1 class="text-2xl font-semibold">Email Terkirim</h1>
              <p class="text-muted-foreground text-sm">
                {{ successMessage }}
              </p>
            </div>

            <div
              v-if="debugToken"
              class="p-4 rounded-lg bg-warning/10 border border-warning/30 text-warning text-xs space-y-2"
            >
              <p class="font-semibold flex items-center gap-1">
                <AlertCircle class="size-4" /> [DEVELOPMENT MODE]
              </p>
              <p>
                Email tidak terkirim karena Resend API tidak diaktifkan, gunakan
                token ini untuk reset password:
              </p>
              <router-link
                :to="`/reset-password?token=${debugToken}`"
                class="block underline text-primary font-semibold truncate hover:text-primary/80"
              >
                Tautan Atur Ulang Kata Sandi
              </router-link>
            </div>

            <Button
              variant="outline"
              size="lg"
              class="w-full"
              @click="router.push('/login')"
            >
              <ArrowLeft class="h-4 w-4" /> Kembali ke Login
            </Button>
          </div>

          <form
            v-else
            class="space-y-4"
            @submit.prevent="onSubmit"
          >
            <div class="flex flex-col items-center gap-1 text-center">
              <h1 class="text-2xl font-semibold">Lupa Kata Sandi?</h1>
              <p class="text-muted-foreground text-sm text-balance">
                Masukkan {{ authConfig.usernameLabel }} Anda untuk menerima
                tautan atur ulang kata sandi
              </p>
            </div>

            <FloatingField
              v-slot="{ componentField }"
              name="login"
              :label="authConfig.usernameLabel"
              required
            >
              <FormControl>
                <Input
                  v-bind="componentField"
                  type="text"
                  autocapitalize="none"
                  autocomplete="username"
                  spellcheck="false"
                />
              </FormControl>
            </FloatingField>

            <Button
              type="submit"
              :disabled="isSubmitting"
              size="lg"
              class="w-full cursor-pointer font-semibold"
            >
              <Loader2
                v-if="isSubmitting"
                class="h-4 w-4 animate-spin"
              />
              {{ isSubmitting ? 'Memproses...' : 'Kirim Tautan Atur Ulang' }}
            </Button>

            <Button
              type="button"
              variant="ghost"
              size="lg"
              class="w-full text-muted-foreground"
              @click="router.push('/login')"
            >
              Kembali ke Login
            </Button>
          </form>
        </div>
      </div>
    </div>
    <LoginHero />
  </div>
</template>
