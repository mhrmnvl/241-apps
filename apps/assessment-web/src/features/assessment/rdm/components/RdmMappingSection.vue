<script setup lang="ts">
import { computed } from 'vue'
import { AlertCircle, Loader2 } from '@lucide/vue'
import { ServiceUnavailable } from '@mts241alikhlash/ui'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { Checkbox } from '@mts241alikhlash/ui/checkbox'
import { FormField, FormItem, FormMessage } from '@mts241alikhlash/ui/form'
import { RadioGroup, RadioGroupItem } from '@mts241alikhlash/ui/radio-group'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import {
  ASSESSMENT_TYPE_LABELS,
  isAssessmentType,
} from '@/features/assessment/assessment-item'
import { useRdmSetting } from '../composables/useRdmSetting'

const { can } = useRoleGuard()
const canUpdate = computed(() => can('assessment-settings.update'))

const {
  assessmentTypes,
  sumatifTypes,
  sasType,
  loading,
  fetching,
  saving,
  loadError,
  saveError,
  isValid,
  reload,
  toggleSumatif,
  setSasType,
  onSubmit,
} = useRdmSetting()

const isLocked = computed(() => !canUpdate.value || saving.value)

function chooseSasType(value: unknown) {
  if (typeof value === 'string' && isAssessmentType(value)) setSasType(value)
}
</script>

<template>
  <Card gap="none">
    <CardHeader standard>
      <CardTitle size="md">Jenis Nilai untuk RDM</CardTitle>
    </CardHeader>

    <CardContent
      variant="standard"
      class="space-y-4"
    >
      <ServiceUnavailable
        v-if="loadError"
        :message="loadError"
        :retry="() => void reload()"
        :is-retrying="fetching"
      />

      <Skeleton
        v-else-if="loading"
        class="h-48 w-full rounded-md"
      />

      <form
        v-else
        id="rdm-setting-form"
        class="grid gap-4 md:grid-cols-2"
        @submit.prevent="onSubmit"
      >
        <FormField name="sumatifTypes">
          <FormItem class="flex flex-col gap-3 rounded-md border p-4">
            <div class="space-y-1">
              <h4 class="font-semibold">Nilai Sumatif</h4>
              <p class="text-control text-muted-foreground">
                Boleh lebih dari satu jenis penilaian.
              </p>
            </div>
            <label
              v-for="type in assessmentTypes"
              :key="type"
              class="flex items-center gap-3 rounded-md px-2 py-1.5 text-control"
            >
              <Checkbox
                :aria-label="`${ASSESSMENT_TYPE_LABELS[type]} untuk Sumatif`"
                :model-value="sumatifTypes.includes(type)"
                :disabled="isLocked || type === sasType"
                @update:model-value="toggleSumatif(type, $event === true)"
              />
              <span class="min-w-0 flex-1 font-medium">
                {{ ASSESSMENT_TYPE_LABELS[type] }}
              </span>
              <span
                v-if="type === sasType"
                class="shrink-0 text-muted-foreground"
              >
                Dipakai untuk SAS
              </span>
            </label>
            <FormMessage />
          </FormItem>
        </FormField>

        <FormField name="sasType">
          <FormItem class="flex flex-col gap-3 rounded-md border p-4">
            <div class="space-y-1">
              <h4 class="font-semibold">Nilai SAS</h4>
              <p class="text-control text-muted-foreground">
                Hanya satu jenis penilaian.
              </p>
            </div>
            <RadioGroup
              :model-value="sasType ?? undefined"
              :disabled="isLocked"
              class="gap-3"
              @update:model-value="chooseSasType"
            >
              <label
                v-for="type in assessmentTypes"
                :key="type"
                class="flex items-center gap-3 rounded-md px-2 py-1.5 text-control"
              >
                <RadioGroupItem
                  :value="type"
                  :aria-label="`${ASSESSMENT_TYPE_LABELS[type]} untuk SAS`"
                />
                <span class="min-w-0 flex-1 font-medium">
                  {{ ASSESSMENT_TYPE_LABELS[type] }}
                </span>
              </label>
            </RadioGroup>
            <FormMessage />
          </FormItem>
        </FormField>

        <Alert
          v-if="saveError"
          variant="destructive"
          class="md:col-span-2"
        >
          <AlertCircle />
          <AlertDescription>{{ saveError }}</AlertDescription>
        </Alert>
      </form>
    </CardContent>

    <CardFooter v-if="canUpdate && !loadError">
      <Button
        type="submit"
        form="rdm-setting-form"
        :disabled="loading || saving || !isValid"
      >
        <Loader2
          v-if="saving"
          class="animate-spin"
        />
        {{ saving ? 'Menyimpan...' : 'Simpan' }}
      </Button>
    </CardFooter>
  </Card>
</template>
