import { usePublishingForm } from '@/features/publishing'
import { storySchema } from '../schemas/storySchema'
import { storyFeature } from '../storyFeature'

export function useStoryForm() {
  return usePublishingForm({
    feature: storyFeature,
    schema: storySchema,
    emptyValues: { kind: '', body: '', name: '', detail: '' },
    toValues: ({ kind, body, name, detail }) => ({ kind, body, name, detail }),
    toBody: (values) => values,
  })
}
