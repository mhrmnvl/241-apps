<script setup lang="ts">
import { Loader2 } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import type { useAcademicSetting } from '../composables/useAcademicSetting'

withDefaults(
  defineProps<{
    title: string
    setting: ReturnType<typeof useAcademicSetting>
    loadingText: string
    hideControls?: boolean
  }>(),
  { hideControls: false },
)

const { can } = useRoleGuard()
</script>

<template>
  <div class="space-y-6 p-4 sm:p-6">
    <Card
      gap="none"
      class="overflow-hidden"
    >
      <CardHeader standard>
        <div class="flex items-center gap-3">
          <CardTitle size="lg">
            {{ title }}
          </CardTitle>
          <Badge
            v-if="setting.isDirty.value"
            variant="warning"
            class="font-semibold"
          >
            Belum disimpan
          </Badge>
        </div>

        <div
          v-if="!hideControls && can('academic-settings.update')"
          class="flex w-full items-center justify-end gap-2 sm:w-auto"
        >
          <Button
            v-if="setting.isDirty.value"
            type="button"
            variant="outline"
            size="sm"
            :disabled="setting.isSaving.value"
            @click="setting.reset"
          >
            Batalkan
          </Button>
          <Button
            type="button"
            size="sm"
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
            {{ setting.isSaving.value ? 'Menyimpan...' : 'Simpan' }}
          </Button>
        </div>
      </CardHeader>

      <CardContent
        variant="standard"
        class="space-y-6"
      >
        <div
          v-if="setting.loading.value"
          class="flex flex-col items-center justify-center space-y-3 py-20 text-muted-foreground"
        >
          <Loader2 class="size-6 animate-spin text-primary" />
          <span class="text-sm font-medium">{{ loadingText }}</span>
        </div>

        <Alert
          v-else-if="setting.loadError.value"
          variant="destructive"
          role="alert"
        >
          <AlertDescription class="flex items-center justify-between gap-2">
            <span>{{ setting.loadError.value }}</span>
            <Button
              type="button"
              variant="outline"
              size="sm"
              @click="void setting.refetch()"
            >
              Muat Ulang
            </Button>
          </AlertDescription>
        </Alert>

        <template v-else>
          <slot />

          <Alert
            v-if="setting.formError.value"
            variant="destructive"
            role="alert"
          >
            <AlertDescription>{{ setting.formError.value }}</AlertDescription>
          </Alert>
        </template>
      </CardContent>
    </Card>
  </div>
</template>
