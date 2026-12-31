import { SAMPLE_FACILITIES } from '@/features/landing/data/sampleActivities'
import { SAMPLE_DOWNLOADS } from '@/features/landing/data/sampleAdmission'
import { SAMPLE_ORGANIZATIONS } from '@/features/landing/data/samplePeople'
import { SAMPLE_DAY } from '@/features/landing/data/sampleSchoolLife'
import {
  PILLAR_TEXTS,
  SAMPLE_VISIT,
} from '@/features/landing/data/schoolPageTexts'
import {
  SAFETY_GUIDES,
  SUPPORT_WAYS,
} from '@/features/landing/data/schoolGuides'
import { SAMPLE_LETTERS } from '@/features/landing/data/sampleServices'
import {
  SAMPLE_MILESTONES,
  SAMPLE_NEEDS,
  SAMPLE_ROLES,
} from '@/features/landing/data/sampleStructure'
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
  SchoolProfileMilestone,
  SchoolProfileOrganization,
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

export function exampleOrganizations(): SchoolProfileOrganization[] {
  return SAMPLE_ORGANIZATIONS.map((item) => ({ ...item }))
}

export function exampleMilestones(): SchoolProfileMilestone[] {
  return SAMPLE_MILESTONES.map(({ year, title, text }) => ({
    year,
    title,
    text,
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

export function exampleVisit(): SchoolProfileFormVisit {
  return {
    days: [...SAMPLE_VISIT.days],
    times: SAMPLE_VISIT.times.join('\n'),
    maxPeople: String(SAMPLE_VISIT.maxPeople),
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
