import { usePublishingForm } from '@/features/publishing'
import { workSchema } from '../schemas/workSchema'
import { workFeature } from '../workFeature'

export function useWorkForm() {
  return usePublishingForm({
    feature: workFeature,
    schema: workSchema,
    emptyValues: {
      kind: '',
      title: '',
      body: '',
      imageFileId: null,
      imageAltText: '',
      studentName: '',
      className: '',
    },
    toValues: (work) => ({
      kind: work.kind,
      title: work.title,
      body: work.body ?? '',
      imageFileId: work.imageFileId ?? null,
      imageAltText: work.imageAltText ?? '',
      studentName: work.studentName,
      className: work.className,
    }),
    toBody: (values) => ({
      ...values,
      body: values.body || null,
      imageAltText: values.imageAltText || null,
    }),
  })
}
