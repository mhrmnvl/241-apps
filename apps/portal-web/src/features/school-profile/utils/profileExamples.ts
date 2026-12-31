import { SAMPLE_FACILITIES } from './activityExamples'
import { SAMPLE_DOWNLOADS } from './downloadExamples'
import { SAMPLE_DAY } from './dayExamples'
import { PILLAR_TEXTS } from '@/features/landing/data/schoolPageTexts'
import {
  SAFETY_GUIDES,
  SUPPORT_WAYS,
} from '@/features/landing/data/schoolGuides'
import { SAMPLE_LETTERS } from './letterExamples'
import { SAMPLE_NEEDS, SAMPLE_ROLES } from './structureExamples'
import { SCHOOL_BUILDINGS } from '../schemas/sitePartFormSchemas'
import { timeText } from '../schemas/schoolLifeFormSchemas'
import type {
  SchoolProfileDayActivity,
  SchoolProfileFacility,
  SchoolProfileFormDownload,
  SchoolProfileFormLetter,
  SchoolProfileFormSafetyGuides,
  SchoolProfileFormStructure,
  SchoolProfileFormVisit,
  SchoolProfileTitledText,
} from '../types'

export function exampleStructure(): SchoolProfileFormStructure {
  return {
    roles: SAMPLE_ROLES.map((role) => ({ ...role })),
    needs: SAMPLE_NEEDS.map((need) => ({ ...need })),
  }
}

export function exampleDownloads(): SchoolProfileFormDownload[] {
  return SAMPLE_DOWNLOADS.map(({ name, text }) => ({
    title: name,
    description: text,
    fileId: null,
  }))
}

export function exampleDayActivities(): SchoolProfileDayActivity[] {
  return SAMPLE_DAY.map(({ start, title, text }) => ({
    startTime: timeText(start),
    title,
    text,
  }))
}

export function exampleLetters(): SchoolProfileFormLetter[] {
  return SAMPLE_LETTERS.map(({ name, needs }) => ({
    name,
    needs: needs.join('\n'),
  }))
}

export function exampleFacilities(): SchoolProfileFacility[] {
  return SCHOOL_BUILDINGS.flatMap(({ value }) =>
    SAMPLE_FACILITIES.filter(({ id }) => id === value.toLowerCase()).map(
      ({ name, text }) => ({ building: value, name, text }),
    ),
  )
}

export const EXAMPLE_VISIT = {
  days: [1, 2, 3, 4, 5, 6],
  times: ['08:00', '09:30', '13:00'],
  maxPeople: 40,
}

export function exampleVisit(): SchoolProfileFormVisit {
  return {
    days: [...EXAMPLE_VISIT.days],
    times: EXAMPLE_VISIT.times.join('\n'),
    maxPeople: String(EXAMPLE_VISIT.maxPeople),
  }
}

export function examplePillars(): SchoolProfileTitledText[] {
  return PILLAR_TEXTS.map((item) => ({ ...item }))
}

export function exampleSupportWays(): SchoolProfileTitledText[] {
  return SUPPORT_WAYS.map(({ title, text }) => ({ title, text }))
}

export function exampleSafetyGuides(): SchoolProfileFormSafetyGuides {
  const stepsOf = (role: string) =>
    SAFETY_GUIDES.find(({ id }) => id === role)?.steps.join('\n') ?? ''
  return {
    victim: stepsOf('victim'),
    witness: stepsOf('witness'),
    parent: stepsOf('parent'),
  }
}
