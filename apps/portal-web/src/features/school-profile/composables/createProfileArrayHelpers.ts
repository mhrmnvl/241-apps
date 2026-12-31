import type { FormValue } from '@mts241alikhlash/ui/form'
import type { SchoolProfileFormValues } from '../types'
import { countOnLevel, MAX_LIST_ITEMS } from '../schemas/profileListSchemas'
import { exampleDownloads, exampleStructure } from '../utils/profileExamples'
import {
  createProfileListHelpers,
  moveItem,
  type ProfileListHelpers,
} from './createProfileListHelpers'

export interface ProfileArrayHelpers extends ProfileListHelpers {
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
  addRole: () => void
  moveRole: (from: number, to: number) => void
  removeRole: (index: number) => void
  addNeed: () => void
  removeNeed: (index: number) => void
  fillStructure: () => void
  addDownload: () => void
  moveDownload: (from: number, to: number) => void
  removeDownload: (index: number) => void
  setDownloadFile: (index: number, fileId: string) => void
  fillDownloads: () => void
}

export function createProfileArrayHelpers(
  values: SchoolProfileFormValues,
  setFieldValue: (name: string, value: FormValue) => void,
): ProfileArrayHelpers {
  return {
    ...createProfileListHelpers(values, setFieldValue),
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
    addRole() {
      const { roles } = values.structure
      if (roles.length >= MAX_LIST_ITEMS) return
      setFieldValue('structure.roles', [
        ...roles,
        {
          id: crypto.randomUUID(),
          name: '',
          duty: '',
          level: countOnLevel(roles, 1) === 0 ? 1 : 3,
        },
      ])
    },
    moveRole(from, to) {
      setFieldValue(
        'structure.roles',
        moveItem(values.structure.roles, from, to),
      )
    },
    removeRole(index) {
      setFieldValue(
        'structure.roles',
        values.structure.roles.filter((_, idx) => idx !== index),
      )
    },
    addNeed() {
      if (values.structure.needs.length >= MAX_LIST_ITEMS) return
      setFieldValue('structure.needs', [
        ...values.structure.needs,
        { label: '', roleId: '' },
      ])
    },
    removeNeed(index) {
      setFieldValue(
        'structure.needs',
        values.structure.needs.filter((_, idx) => idx !== index),
      )
    },
    fillStructure() {
      setFieldValue('structure', exampleStructure())
    },
    addDownload() {
      if (values.downloads.length >= MAX_LIST_ITEMS) return
      setFieldValue('downloads', [
        ...values.downloads,
        { title: '', description: '', fileId: null },
      ])
    },
    moveDownload(from, to) {
      setFieldValue('downloads', moveItem(values.downloads, from, to))
    },
    removeDownload(index) {
      setFieldValue(
        'downloads',
        values.downloads.filter((_, idx) => idx !== index),
      )
    },
    setDownloadFile(index, fileId) {
      setFieldValue(`downloads[${index}].fileId`, fileId)
    },
    fillDownloads() {
      setFieldValue('downloads', exampleDownloads())
    },
  }
}
