import type {
  SchoolProfileEditorial,
  SchoolProfileFormValues,
  SchoolProfileTitledText,
} from '../types'
import { splitLines } from '../utils/splitLines'
import { youtubeAddress, youtubeId } from '../utils/youtubeId'
import { visitTimes, WEEKDAYS } from './sitePartFormSchemas'

type SiteParts = Pick<
  SchoolProfileFormValues,
  | 'facilities'
  | 'uniforms'
  | 'video'
  | 'visit'
  | 'pillars'
  | 'supportWays'
  | 'safetyGuides'
>

export function toFormParts(editorial: SchoolProfileEditorial): SiteParts {
  const { video, visit, safetyGuides } = editorial
  return {
    facilities: (editorial.facilities ?? []).map((item) => ({ ...item })),
    uniforms: WEEKDAYS.map(
      (day) =>
        editorial.uniforms?.find(({ dayOfWeek }) => dayOfWeek === day)
          ?.outfit ?? 'NONE',
    ),
    video: {
      address: video ? youtubeAddress(video.videoId) : '',
      title: video?.title ?? '',
    },
    visit: {
      days: [...(visit?.days ?? [])],
      times: (visit?.times ?? []).join('\n'),
      maxPeople: visit ? String(visit.maxPeople) : '',
    },
    pillars: (editorial.pillars ?? []).map((item) => ({ ...item })),
    supportWays: (editorial.supportWays ?? []).map((item) => ({ ...item })),
    safetyGuides: {
      victim: (safetyGuides?.victim ?? []).join('\n'),
      witness: (safetyGuides?.witness ?? []).join('\n'),
      parent: (safetyGuides?.parent ?? []).join('\n'),
    },
  }
}

function trimmed({ title, text }: SchoolProfileTitledText) {
  return { title: title.trim(), text: text.trim() }
}

export function toDraftParts(
  values: SchoolProfileFormValues,
): Required<Pick<SchoolProfileEditorial, keyof SiteParts>> {
  const { video, visit, safetyGuides } = values
  const videoId = youtubeId(video.address)
  return {
    facilities: values.facilities.map(({ building, name, text }) => ({
      building,
      name: name.trim(),
      text: text.trim(),
    })),
    uniforms: values.uniforms.flatMap((outfit, index) =>
      outfit === 'NONE' ? [] : [{ dayOfWeek: index + 1, outfit }],
    ),
    video: videoId ? { videoId, title: video.title.trim() } : null,
    visit:
      visit.days.length > 0
        ? {
            days: [...visit.days],
            times: visitTimes(visit.times),
            maxPeople: Number(visit.maxPeople),
          }
        : null,
    pillars: values.pillars.map(trimmed),
    supportWays: values.supportWays.map(trimmed),
    safetyGuides: {
      victim: splitLines(safetyGuides.victim),
      witness: splitLines(safetyGuides.witness),
      parent: splitLines(safetyGuides.parent),
    },
  }
}
