<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import { Loader2 } from '@lucide/vue'
import { BackButton } from '@mts241alikhlash/ui'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { FloatingField, FormControl, useForm } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { userRoleApi } from '../api/userRoleApi'
import { userAccountSchema } from '../schemas/userAccountSchema'
import type { UpdateUserPayload } from '../types'
import { queryKeys } from '@/shared/queryKeys'

const route = useRoute()
const router = useRouter()
const queryClient = useQueryClient()

const userId = computed(() => String(route.params.id ?? ''))
const passwordLabels = {
  password: 'Kata Sandi Baru',
  confirmPassword: 'Konfirmasi Kata Sandi Baru',
}
const currentUsername = ref('')
const submitError = ref<string | null>(null)

const initialValues = { username: '', password: '', confirmPassword: '' }
const { handleSubmit, resetForm } = useForm({
  validationSchema: userAccountSchema,
  initialValues,
})

const userQuery = useQuery({
  queryKey: queryKeys.usersById(userId),
  queryFn: () => userRoleApi.getUserById(userId.value),
  enabled: computed(() => userId.value.length > 0),
})

watch(
  () => userQuery.data.value,
  (user) => {
    if (!user) return
    currentUsername.value = user.username
    resetForm({ values: { ...initialValues, username: user.username } })
  },
  { immediate: true },
)

const updateMutation = useMutation({
  mutationFn: (payload: UpdateUserPayload) =>
    userRoleApi.updateUser(userId.value, payload),
  onSuccess: () => {
    void queryClient.invalidateQueries({ queryKey: queryKeys.users })
    toast.success('Akun pengguna berhasil diperbarui.')
    goBack()
  },
  onError: (error: unknown) => {
    submitError.value = readServiceError(error, 'Gagal memperbarui akun.')
  },
})

function goBack() {
  void router.push({ name: 'UserRole' })
}

const onSubmit = handleSubmit((values) => {
  submitError.value = null
  const payload: UpdateUserPayload = {}
  if (values.username && values.username !== currentUsername.value) {
    payload.username = values.username
  }
  if (values.password) payload.password = values.password
  if (Object.keys(payload).length === 0) {
    toast.info('Tidak ada perubahan untuk disimpan.')
    return
  }
  updateMutation.mutate(payload)
})

useBreadcrumbs(() => {
  const name = currentUsername.value
  if (!name) return null
  const trail = route.meta.breadcrumbs ?? []
  return [...trail.slice(0, -1), { title: name }]
})
</script>

<template>
  <div class="w-full space-y-6 p-4 sm:p-6">
    <Card
      gap="none"
      class="overflow-hidden"
    >
      <CardHeader standard>
        <div class="flex items-center gap-3">
          <BackButton
            label="Kembali ke daftar pengguna"
            @click="goBack"
          />
          <CardTitle size="lg">Ubah Akun Pengguna</CardTitle>
        </div>
      </CardHeader>

      <CardContent variant="standard">
        <div
          v-if="userQuery.isPending.value"
          class="flex items-center justify-center py-12"
        >
          <span class="text-sm text-muted-foreground">
            Memuat data pengguna...
          </span>
        </div>

        <Alert
          v-else-if="userQuery.isError.value"
          variant="destructive"
          role="alert"
        >
          <AlertDescription>
            Gagal memuat data pengguna. Silakan muat ulang halaman.
          </AlertDescription>
        </Alert>

        <form
          v-else
          class="space-y-6"
          @submit.prevent="onSubmit"
        >
          <Alert
            v-if="submitError"
            variant="destructive"
            role="alert"
          >
            <AlertDescription>{{ submitError }}</AlertDescription>
          </Alert>

          <div class="rounded-xl border bg-card p-4 space-y-4 text-sm">
            <h3 class="text-sm font-semibold">Kredensial Akun</h3>

            <FloatingField
              v-slot="{ componentField }"
              name="username"
              label="Username"
              required
            >
              <FormControl>
                <Input
                  v-bind="componentField"
                  :disabled="updateMutation.isPending.value"
                />
              </FormControl>
            </FloatingField>

            <div class="grid grid-cols-1 gap-4 sm:grid-cols-2">
              <FloatingField
                v-for="(label, name) in passwordLabels"
                :key="name"
                v-slot="{ componentField }"
                :name="name"
                :label="label"
              >
                <FormControl>
                  <Input
                    type="password"
                    v-bind="componentField"
                    :disabled="updateMutation.isPending.value"
                  />
                </FormControl>
              </FloatingField>
            </div>
          </div>

          <div class="flex items-center justify-end gap-3">
            <Button
              type="button"
              variant="outline"
              :disabled="updateMutation.isPending.value"
              @click="goBack"
            >
              Batal
            </Button>
            <Button
              type="submit"
              :disabled="updateMutation.isPending.value"
            >
              <Loader2
                v-if="updateMutation.isPending.value"
                class="size-4 animate-spin"
              />
              {{
                updateMutation.isPending.value
                  ? 'Menyimpan...'
                  : 'Simpan Perubahan'
              }}
            </Button>
          </div>
        </form>
      </CardContent>
    </Card>
  </div>
</template>
