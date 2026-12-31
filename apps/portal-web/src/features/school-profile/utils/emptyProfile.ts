import { WEEKDAYS } from '../schemas/sitePartFormSchemas'
import type { SchoolProfileFormValues } from '../types'

export function emptyProfile(): SchoolProfileFormValues {
  return {
    hero: {
      headline: '',
      description: '',
      primaryCtaLabel: '',
      primaryCtaUrl: '',
      slides: [],
    },
    about: {
      principalGreetingTitle: '',
      principalGreetingBody: '',
      principalPhotoFileId: null,
      history: '',
      vision: '',
      missions: [],
      accreditation: { grade: '', certificateNumber: '', year: '' },
      serviceHours: '',
    },
    highlights: [],
    gravityPills: [],
    structure: { roles: [], needs: [] },
    downloads: [],
    organizations: [],
    milestones: [],
    graduates: [],
    dayActivities: [],
    letters: [],
    facilities: [],
    uniforms: WEEKDAYS.map(() => 'NONE'),
    video: { address: '', title: '' },
    visit: { days: [], times: '', maxPeople: '' },
    pillars: [],
    supportWays: [],
    safetyGuides: { victim: '', witness: '', parent: '' },
  }
}
