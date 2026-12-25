<script setup lang="ts">
import PasswordStrength from '../../auth/components/PasswordStrength.vue'
import { passwordError, usePasswordVerdict } from '../../auth/passwordPolicy'
import { changePasswordSchema } from '../schemas/change-password.schema'
import { authApi } from '../../auth'
import { toast } from 'vue-sonner'
import { Button } from '@mts241alikhlash/ui/button'
import { Input } from '@mts241alikhlash/ui/input'
import {
  FloatingField,
  FormControl,
  toTypedSchema,
  useForm,
} from '@mts241alikhlash/ui/form'
import { Loader2 } from '@lucide/vue'
import { notifyError } from '@mts241alikhlash/web-shared/utils/notify-error'

const formSchema = toTypedSchema(changePasswordSchema)

const {
  values: fields,
  isSubmitting,
  handleSubmit,
  resetForm,
} = useForm({
  validationSchema: formSchema,
  initialValues: {
    currentPassword: '',
    newPassword: '',
    confirmPassword: '',
  },
})

const verdict = usePasswordVerdict(() => fields.newPassword)

const onSubmit = handleSubmit(async (values) => {
  try {
    await authApi.changePassword({
      currentPassword: values.currentPassword,
      newPassword: values.newPassword,
    })
    toast.success(
      'Kata sandi berhasil diubah. Sesi di perangkat lain telah dicabut.',
    )
    resetForm()
  } catch (error) {
    const message = passwordError(error)
    if (message && values.newPassword === fields.newPassword)
      verdict.value = message
    else if (!message) notifyError(error, 'Gagal mengubah kata sandi.')
  }
})
</script>

<template>
  <div class="py-4">
    <form
      class="space-y-2"
      @submit.prevent="onSubmit"
    >
      <FloatingField
        v-slot="{ componentField }"
        name="currentPassword"
        label="Kata Sandi Saat Ini"
        required
      >
        <FormControl>
          <Input
            v-bind="componentField"
            type="password"
          />
        </FormControl>
      </FloatingField>

      <FloatingField
        v-slot="{ componentField }"
        name="newPassword"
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
        :password="fields.newPassword"
        :error="verdict"
      />

      <FloatingField
        v-slot="{ componentField }"
        name="confirmPassword"
        label="Konfirmasi Kata Sandi Baru"
        required
      >
        <FormControl>
          <Input
            v-bind="componentField"
            type="password"
          />
        </FormControl>
      </FloatingField>

      <div class="flex justify-end pt-4">
        <Button
          type="submit"
          :disabled="isSubmitting"
        >
          <Loader2
            v-if="isSubmitting"
            class="h-4 w-4 animate-spin"
          />
          {{ isSubmitting ? 'Menyimpan...' : 'Ubah Kata Sandi' }}
        </Button>
      </div>
    </form>
  </div>
</template>
