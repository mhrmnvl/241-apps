<script setup lang="ts">
import type { DialogRootEmits, DialogRootProps } from 'reka-ui'
import { reactiveOmit } from '@vueuse/core'
import { DialogRoot, useForwardProps } from 'reka-ui'

const props = defineProps<DialogRootProps & { busy?: boolean }>()
const emit = defineEmits<DialogRootEmits>()

const forwarded = useForwardProps(reactiveOmit(props, 'busy'))

function setOpen(value: boolean) {
  if (value || !props.busy) emit('update:open', value)
}
</script>

<template>
  <DialogRoot
    v-slot="slotProps"
    data-slot="dialog"
    v-bind="forwarded"
    @update:open="setOpen"
  >
    <slot v-bind="slotProps" />
  </DialogRoot>
</template>
