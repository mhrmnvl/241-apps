<script setup lang="ts">
import { computed, useId } from 'vue'
import { AlertCircle, Loader2 } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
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
import {
  FormControl,
  FormField,
  FormItem,
  FormMessage,
} from '@mts241alikhlash/ui/form'
import { RadioGroup, RadioGroupItem } from '@mts241alikhlash/ui/radio-group'
import {
  ASSESSMENT_TYPE_LABELS,
  isAssessmentType,
} from '@/features/assessment/assessment-item'
import { useRdmSetting } from '../composables/useRdmSetting'

const { can } = useRoleGuard()
const canUpdate = computed(() => can('assessment-settings.update'))
const idPrefix = useId()
const setting = useRdmSetting()

const sasModel = computed<string>({
  get: () => setting.sasType.value ?? '',
  set: (value: string) => {
    if (isAssessmentType(value)) setting.setSasType(value)
  },
})

const canSave = computed(
  () =>
    canUpdate.value &&
    !setting.loading.value &&
    !setting.saving.value &&
    setting.isValid.value,
)
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Pengaturan Ekspor Nilai</CardTitle>
      </CardHeader>

      <CardContent
        variant="standard"
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto"
      >
        <p class="text-control text-muted-foreground">
          Atur jenis penilaian yang dikirim ke template Sumatif dan template SAS
          RDM.
        </p>

        <div
          v-if="setting.loadError.value"
          role="alert"
          class="space-y-3 rounded-md border p-4"
        >
          <p class="text-control text-destructive">
            {{ setting.loadError.value }}
          </p>
          <Button
            type="button"
            variant="outline"
            @click="setting.reload"
          >
            Coba Lagi
          </Button>
        </div>

        <div
          v-else-if="setting.loading.value"
          class="flex items-center gap-2 text-control text-muted-foreground"
        >
          <Loader2 class="size-4 animate-spin" />
          Memuat pengaturan ekspor nilai...
        </div>

        <form
          v-else
          id="rdm-setting-form"
          class="space-y-4"
          @submit.prevent="setting.onSubmit"
        >
          <div class="grid gap-4 md:grid-cols-2">
            <FormField name="sumatifTypes">
              <FormItem class="flex flex-col gap-3 rounded-md border p-4">
                <div class="space-y-1">
                  <h4 class="text-md font-semibold">Template Sumatif</h4>
                  <p class="text-control text-muted-foreground">
                    Pilih satu atau beberapa jenis penilaian untuk dikirim ke
                    template Nilai Sumatif RDM.
                  </p>
                </div>

                <FormControl>
                  <div class="space-y-2">
                    <label
                      v-for="type in setting.assessmentTypes"
                      :key="type"
                      :for="`${idPrefix}-sumatif-${type}`"
                      class="flex items-center gap-3 rounded-md border px-3 py-2 text-control transition-colors"
                      :class="
                        type === setting.sasType.value ||
                        !canUpdate ||
                        setting.saving.value
                          ? 'cursor-not-allowed bg-muted/30 text-muted-foreground opacity-60'
                          : 'cursor-pointer hover:bg-muted/30'
                      "
                    >
                      <Checkbox
                        :id="`${idPrefix}-sumatif-${type}`"
                        :model-value="
                          setting.sumatifTypes.value.includes(type) &&
                          type !== setting.sasType.value
                        "
                        :disabled="
                          type === setting.sasType.value ||
                          !canUpdate ||
                          setting.saving.value
                        "
                        @update:model-value="
                          setting.toggleSumatif(type, $event === true)
                        "
                      />
                      <span class="min-w-0 flex-1 font-medium">
                        {{ ASSESSMENT_TYPE_LABELS[type] }}
                      </span>
                      <span
                        v-if="type === setting.sasType.value"
                        class="shrink-0 text-muted-foreground"
                      >
                        Dipakai untuk SAS
                      </span>
                    </label>
                  </div>
                </FormControl>

                <FormMessage />
              </FormItem>
            </FormField>

            <FormField name="sasType">
              <FormItem class="flex flex-col gap-3 rounded-md border p-4">
                <div class="space-y-1">
                  <h4 class="text-md font-semibold">Template SAS</h4>
                  <p class="text-control text-muted-foreground">
                    Pilih satu jenis penilaian untuk dikirim ke template Nilai
                    SAS RDM.
                  </p>
                </div>

                <FormControl>
                  <RadioGroup
                    v-model="sasModel"
                    :disabled="!canUpdate || setting.saving.value"
                    class="gap-2"
                  >
                    <label
                      v-for="type in setting.assessmentTypes"
                      :key="type"
                      :for="`${idPrefix}-sas-${type}`"
                      class="flex items-center gap-3 rounded-md border px-3 py-2 text-control transition-colors"
                      :class="
                        !canUpdate || setting.saving.value
                          ? 'cursor-not-allowed bg-muted/30 text-muted-foreground opacity-60'
                          : 'cursor-pointer hover:bg-muted/30 has-[[data-state=checked]]:border-primary has-[[data-state=checked]]:bg-primary/5'
                      "
                    >
                      <RadioGroupItem
                        :id="`${idPrefix}-sas-${type}`"
                        :value="type"
                        :disabled="!canUpdate || setting.saving.value"
                      />
                      <span class="min-w-0 flex-1 font-medium">
                        {{ ASSESSMENT_TYPE_LABELS[type] }}
                      </span>
                    </label>
                  </RadioGroup>
                </FormControl>

                <FormMessage />
              </FormItem>
            </FormField>
          </div>

          <Alert
            v-if="setting.saveError.value"
            variant="destructive"
          >
            <AlertCircle class="size-4" />
            <AlertDescription>{{ setting.saveError.value }}</AlertDescription>
          </Alert>
        </form>
      </CardContent>

      <CardFooter v-if="canUpdate">
        <Button
          type="submit"
          form="rdm-setting-form"
          :disabled="!canSave"
        >
          <Loader2
            v-if="setting.saving.value"
            class="size-4 animate-spin"
          />
          {{ setting.saving.value ? 'Menyimpan...' : 'Simpan Pengaturan' }}
        </Button>
      </CardFooter>
      <CardFooter
        v-else
        plain
      />
    </Card>
  </div>
</template>
