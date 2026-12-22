<script setup lang="ts">
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Dialog,
  DialogBody,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@mts241alikhlash/ui/dialog'

defineOptions({ inheritAttrs: false })

const props = withDefaults(
  defineProps<{
    open: boolean
    title: string
    description?: string
    submitLabel: string
    submittingLabel?: string
    submitTestId?: string
    cancelLabel?: string
    submitting?: boolean
    submitDisabled?: boolean
    twoColumns?: boolean
    errorMessage?: string | null
    destructive?: boolean
    size?: 'md' | 'xl'
  }>(),
  {
    description: undefined,
    submittingLabel: undefined,
    submitTestId: undefined,
    cancelLabel: 'Batal',
    errorMessage: null,
    size: 'md',
  },
)

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: []
}>()

function setOpen(value: boolean) {
  if (!props.submitting) emit('update:open', value)
}

function submit() {
  if (!props.submitting && !props.submitDisabled) emit('submit')
}
</script>

<template>
  <Dialog
    :open="open"
    @update:open="setOpen"
  >
    <DialogContent
      v-bind="$attrs"
      :size="size"
    >
      <DialogHeader standard>
        <DialogTitle>{{ title }}</DialogTitle>
        <DialogDescription v-if="description">
          {{ description }}
        </DialogDescription>
      </DialogHeader>
      <form
        class="flex min-h-0 flex-1 flex-col"
        @submit.prevent="submit"
      >
        <DialogBody
          :class="twoColumns ? 'grid gap-4 sm:grid-cols-2' : 'space-y-4'"
        >
          <Alert
            v-if="errorMessage"
            variant="destructive"
            role="alert"
            :class="{ 'sm:col-span-2': twoColumns }"
          >
            <AlertDescription>{{ errorMessage }}</AlertDescription>
          </Alert>
          <slot />
        </DialogBody>
        <DialogFooter
          standard
          class="justify-between"
        >
          <Button
            type="button"
            variant="outline"
            :disabled="submitting"
            @click="setOpen(false)"
          >
            {{ cancelLabel }}
          </Button>
          <Button
            type="submit"
            :variant="destructive ? 'destructive' : 'default'"
            :disabled="submitting || submitDisabled"
            :data-testid="submitTestId"
          >
            {{ submitting ? (submittingLabel ?? submitLabel) : submitLabel }}
          </Button>
        </DialogFooter>
      </form>
    </DialogContent>
  </Dialog>
</template>
