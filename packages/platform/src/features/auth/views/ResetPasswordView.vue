<script setup lang="ts">
import PasswordStrength from '../components/PasswordStrength.vue'
import {
  resetPasswordSchema,
  passwordError,
  usePasswordVerdict,
} from '../passwordPolicy'
import { ref, onMounted } from 'vue'
import { authConfig } from '../config'
import { useRouter, useRoute } from 'vue-router'
import { authApi } from '../api/authApi'
import { Button } from '@mts241alikhlash/ui/button'
import { Input } from '@mts241alikhlash/ui/input'
import {
  FloatingField,
  FormControl,
  toTypedSchema,
  useForm,
} from '@mts241alikhlash/ui/form'
import { toast } from 'vue-sonner'
import AuthLogo from '../components/AuthLogo.vue'
import LoginHero from '../components/LoginHero.vue'
import { CheckCircle2, AlertTriangle, Loader2 } from '@lucide/vue'
import { notifyError } from '@mts241alikhlash/web-shared/utils/notify-error'

const router = useRouter()
const route = useRoute()
const success = ref(false)
const token = ref<string>('')

onMounted(() => {
  const tokenVal = route.query.token as string
  if (!tokenVal) {
    toast.error('Token atur ulang kata sandi tidak ditemukan di URL.')
  } else {
    token.value = tokenVal
  }
})

const {
  values: fields,
  isSubmitting,
  handleSubmit,
} = useForm({
  validationSchema: toTypedSchema(resetPasswordSchema),
  initialValues: {
    password: '',
    confirmPassword: '',
  },
})

const verdict = usePasswordVerdict(() => fields.password)

const onSubmit = handleSubmit(async (values) => {
  if (!token.value) {
    toast.error(
      'Token atur ulang tidak valid. Silakan ajukan ulang lupa kata sandi.',
    )
    return
  }
  try {
    await authApi.resetPassword({
      token: token.value,
      newPassword: values.password,
    })
    success.value = true
    toast.success('Kata sandi berhasil diatur ulang')
  } catch (error) {
    const message = passwordError(error)
    if (message && values.password === fields.password) verdict.value = message
    else if (!message) notifyError(error, 'Gagal mengatur ulang kata sandi.')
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
            v-if="!token"
            class="space-y-6 text-center flex flex-col items-center"
          >
            <div
              class="w-12 h-12 rounded-full bg-destructive-soft flex items-center justify-center text-destructive mb-2"
            >
              <AlertTriangle class="size-6" />
            </div>
            <h1 class="text-2xl font-semibold">Token Tidak Valid</h1>
            <p class="text-muted-foreground text-sm">
              Tautan atur ulang tidak memiliki token yang valid. Silakan ajukan
              kembali melalui halaman Lupa Password.
            </p>
            <Button
              size="lg"
              class="w-full"
              @click="router.push('/forgot-password')"
            >
              Ke Halaman Lupa Kata Sandi
            </Button>
          </div>

          <div
            v-else-if="success"
            class="space-y-6 text-center flex flex-col items-center"
          >
            <div
              class="w-12 h-12 rounded-full bg-success-soft flex items-center justify-center text-success mb-2"
            >
              <CheckCircle2 class="size-6" />
            </div>
            <h1 class="text-2xl font-semibold">Atur Ulang Sukses</h1>
            <p class="text-muted-foreground text-sm">
              Kata sandi Anda telah berhasil diperbarui. Silakan login kembali
              menggunakan password baru Anda.
            </p>
            <Button
              size="lg"
              class="w-full font-semibold"
              @click="router.push('/login')"
            >
              Masuk Sekarang
            </Button>
          </div>

          <form
            v-else
            class="space-y-4"
            @submit.prevent="onSubmit"
          >
            <div class="flex flex-col items-center gap-1 text-center">
              <h1 class="text-2xl font-semibold">Atur Ulang Kata Sandi</h1>
              <p class="text-muted-foreground text-sm text-balance">
                Masukkan kata sandi baru Anda untuk memulihkan akses akun
              </p>
            </div>

            <div class="space-y-2">
              <FloatingField
                v-slot="{ componentField }"
                name="password"
                label="Kata Sandi Baru"
                required
              >
                <FormControl>
                  <Input
                    v-bind="componentField"
                    type="password"
                  />
                </FormControl>
              </FloatingField>
              <PasswordStrength
                :password="fields.password"
                :error="verdict"
              />

              <FloatingField
                v-slot="{ componentField }"
                name="confirmPassword"
                label="Konfirmasi Kata Sandi"
                required
              >
                <FormControl>
                  <Input
                    v-bind="componentField"
                    type="password"
                  />
                </FormControl>
              </FloatingField>
            </div>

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
              {{
                isSubmitting ? 'Mengatur ulang...' : 'Simpan Kata Sandi Baru'
              }}
            </Button>
          </form>
        </div>
      </div>
    </div>
    <LoginHero />
  </div>
</template>
