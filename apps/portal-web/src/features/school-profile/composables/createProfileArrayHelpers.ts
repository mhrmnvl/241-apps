import type { FormValue } from '@mts241alikhlash/ui/form'
import type { SchoolProfileFormValues } from '../types'

function moveItem<T>(list: readonly T[], from: number, to: number): T[] {
  if (to < 0 || to >= list.length) return [...list]
  const next = [...list]
  const [moved] = next.splice(from, 1)
  next.splice(to, 0, moved)
  return next
}

export interface ProfileArrayHelpers {
  addSlide: () => void
  moveSlide: (from: number, to: number) => void
  removeSlide: (index: number) => void
  setSlideMedia: (
    index: number,
    field: 'fileId' | 'builtInSrc',
    value: string | null,
  ) => void
  setPrincipalPhoto: (value: string | null) => void
  addMission: () => void
  moveMission: (from: number, to: number) => void
  removeMission: (index: number) => void
  clearAccreditation: () => void
  addHighlight: () => void
  moveHighlight: (from: number, to: number) => void
  removeHighlight: (index: number) => void
  addPill: () => void
  removePill: (index: number) => void
}

export function createProfileArrayHelpers(
  values: SchoolProfileFormValues,
  setFieldValue: (name: string, value: FormValue) => void,
): ProfileArrayHelpers {
  return {
    addSlide() {
      if (values.hero.slides.length >= 10) return
      setFieldValue('hero.slides', [
        ...values.hero.slides,
        {
          fileId: null,
          builtInSrc: '/hero/baiat.webp',
          title: '',
          caption: '',
          alt: '',
        },
      ])
    },
    moveSlide(from, to) {
      setFieldValue('hero.slides', moveItem(values.hero.slides, from, to))
    },
    removeSlide(index) {
      setFieldValue(
        'hero.slides',
        values.hero.slides.filter((_, idx) => idx !== index),
      )
    },
    setSlideMedia(index, field, value) {
      setFieldValue(`hero.slides[${index}].${field}`, value)
    },
    setPrincipalPhoto(value) {
      setFieldValue('about.principalPhotoFileId', value)
    },
    addMission() {
      if (values.about.missions.length >= 20) return
      setFieldValue('about.missions', [...values.about.missions, ''])
    },
    moveMission(from, to) {
      setFieldValue('about.missions', moveItem(values.about.missions, from, to))
    },
    removeMission(index) {
      setFieldValue(
        'about.missions',
        values.about.missions.filter((_, idx) => idx !== index),
      )
    },
    clearAccreditation() {
      setFieldValue('about.accreditation', {
        grade: '',
        certificateNumber: '',
        year: '',
      })
    },
    addHighlight() {
      if (values.highlights.length >= 8) return
      setFieldValue('highlights', [
        ...values.highlights,
        { title: '', description: '' },
      ])
    },
    moveHighlight(from, to) {
      setFieldValue('highlights', moveItem(values.highlights, from, to))
    },
    removeHighlight(index) {
      setFieldValue(
        'highlights',
        values.highlights.filter((_, idx) => idx !== index),
      )
    },
    addPill() {
      if (values.gravityPills.length >= 16) return
      setFieldValue('gravityPills', [...values.gravityPills, ''])
    },
    removePill(index) {
      setFieldValue(
        'gravityPills',
        values.gravityPills.filter((_, idx) => idx !== index),
      )
    },
  }
}
