<script setup lang="ts">
import { computed, watch } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { AlertCircle } from '@lucide/vue'
import { ServiceUnavailable } from '@mts241alikhlash/ui'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { FloatingField, FormControl, useForm } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { schoolUnitApi } from '../api/schoolUnitApi'
import type { ReplaceSocialMediasPayload } from '../types'
import { queryKeys } from '@/shared/queryKeys'

defineProps<{
  id: string
  formError: string | null
  isSaving: boolean
}>()

const emit = defineEmits<{
  save: [payload: ReplaceSocialMediasPayload]
}>()

const choicesQuery = useQuery({
  queryKey: queryKeys.schoolUnitSocialMedias,
  queryFn: schoolUnitApi.getSocialMedias,
})
const choices = computed(() => choicesQuery.data.value ?? [])

const { handleSubmit, resetForm } = useForm<{ usernames: string[] }>({
  initialValues: { usernames: [] },
})

watch(
  choices,
  (items) => {
    resetForm({
      values: { usernames: items.map((item) => item.username ?? '') },
    })
  },
  { immediate: true },
)

const onSave = handleSubmit(({ usernames }) => {
  emit('save', {
    socialMedias: choices.value.map((item, index) => ({
      socialMediaId: item.socialMediaId,
      username: usernames[index] ?? '',
    })),
  })
})
</script>

<template>
  <ServiceUnavailable
    v-if="choicesQuery.isError.value"
    subject="Media sosial"
    :message="
      readServiceError(choicesQuery.error.value, 'Gagal memuat media sosial.')
    "
    :retry="() => void choicesQuery.refetch()"
    :is-retrying="choicesQuery.isFetching.value"
  />
  <Skeleton
    v-else-if="choicesQuery.isPending.value"
    class="h-32 w-full rounded-lg"
  />
  <form
    v-else
    :id="id"
    class="space-y-4"
    @submit.prevent="onSave"
  >
    <Alert
      v-if="formError"
      variant="destructive"
      role="alert"
    >
      <AlertCircle class="size-4" />
      <AlertDescription>{{ formError }}</AlertDescription>
    </Alert>

    <p class="text-muted-foreground">
      Isi nama akunnya saja, misalnya mts241alikhlash. Kosongkan yang tidak
      dipakai. Tautannya tampil di bagian kontak situs sekolah.
    </p>

    <div class="grid gap-4 md:grid-cols-2">
      <FloatingField
        v-for="(item, index) in choices"
        :key="item.socialMediaId"
        v-slot="{ componentField }"
        :name="`usernames[${index}]`"
        :label="item.name"
      >
        <FormControl>
          <Input
            v-bind="componentField"
            :disabled="isSaving"
          />
        </FormControl>
      </FloatingField>
    </div>
  </form>
</template>
