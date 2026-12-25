<script setup lang="ts">
import { AlertCircle, Loader2, Save } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { PageCard, ServiceUnavailable } from '@mts241alikhlash/ui'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import type { useAcademicSetting } from '../composables/useAcademicSetting'

withDefaults(
  defineProps<{
    title: string
    setting: ReturnType<typeof useAcademicSetting>
    hideControls?: boolean
  }>(),
  { hideControls: false },
)

const { can } = useRoleGuard()
</script>

<template>
  <PageCard :title="title">
    <div
      v-if="setting.loading.value"
      class="max-w-3xl space-y-4"
    >
      <Skeleton class="h-9 w-full" />
      <Skeleton class="h-20 w-full" />
    </div>

    <ServiceUnavailable
      v-else-if="setting.loadError.value"
      subject="Pengaturan akademik"
      :message="setting.loadError.value"
      :retry="() => void setting.refetch()"
    />

    <template v-else>
      <slot />

      <Alert
        v-if="setting.formError.value"
        variant="destructive"
        role="alert"
      >
        <AlertCircle class="size-4" />
        <AlertDescription>{{ setting.formError.value }}</AlertDescription>
      </Alert>
    </template>

    <template
      v-if="!hideControls && can('academic-settings.update')"
      #footer
    >
      <Badge
        v-if="setting.isDirty.value"
        variant="warning"
        class="mr-auto"
      >
        Belum disimpan
      </Badge>
      <Button
        v-if="setting.isDirty.value"
        type="button"
        variant="outline"
        :disabled="setting.isSaving.value"
        @click="setting.reset"
      >
        Batalkan
      </Button>
      <Button
        type="button"
        :disabled="
          !setting.isDirty.value ||
          !setting.isValid.value ||
          setting.isSaving.value
        "
        @click="void setting.save()"
      >
        <Loader2
          v-if="setting.isSaving.value"
          class="size-4 animate-spin"
        />
        <Save
          v-else
          class="size-4"
        />
        Simpan
      </Button>
    </template>
  </PageCard>
</template>
