import { defineComponent } from 'vue'
import { FormField } from '@mts241alikhlash/ui/form'

export const floatingFieldWrap = defineComponent({
  components: { FormField },
  props: {
    name: { type: String, required: true },
    label: { type: String, default: '' },
  },
  template:
    '<FormField v-slot="field" :name="name"><div :data-field="name"><label>{{ label }}</label><slot v-bind="field" /><p v-if="field.errorMessage">{{ field.errorMessage }}</p></div></FormField>',
})
