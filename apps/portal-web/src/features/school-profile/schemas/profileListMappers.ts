import type { SchoolProfileEditorial, SchoolProfileFormValues } from '../types'
import { splitLines } from '../utils/splitLines'

type ProfileLists = Pick<
  SchoolProfileFormValues,
  | 'structure'
  | 'downloads'
  | 'organizations'
  | 'milestones'
  | 'graduates'
  | 'dayActivities'
  | 'letters'
>

export function toFormLists(editorial: SchoolProfileEditorial): ProfileLists {
  return {
    structure: {
      roles: (editorial.structure?.roles ?? []).map((role) => ({ ...role })),
      needs: (editorial.structure?.needs ?? []).map((need) => ({ ...need })),
    },
    downloads: (editorial.downloads ?? []).map((item) => ({
      title: item.title,
      description: item.description ?? '',
      fileId: item.fileId,
    })),
    organizations: (editorial.organizations ?? []).map((item) => ({ ...item })),
    milestones: (editorial.milestones ?? []).map((item) => ({ ...item })),
    graduates: (editorial.graduates ?? []).map(
      ({ name, interest, text, schools }) => ({
        name,
        interest,
        text,
        schools: (schools ?? []).join('\n'),
      }),
    ),
    dayActivities: (editorial.dayActivities ?? []).map((item) => ({ ...item })),
    letters: (editorial.letters ?? []).map(({ name, needs }) => ({
      name,
      needs: needs.join('\n'),
    })),
  }
}

export function toDraftLists(
  values: SchoolProfileFormValues,
): Required<Pick<SchoolProfileEditorial, keyof ProfileLists>> {
  return {
    structure: {
      roles: values.structure.roles.map((role) => ({
        id: role.id,
        name: role.name.trim(),
        duty: role.duty.trim(),
        level: role.level,
      })),
      needs: values.structure.needs.map((need) => ({
        label: need.label.trim(),
        roleId: need.roleId,
      })),
    },
    downloads: values.downloads.flatMap((item) =>
      item.fileId
        ? [
            {
              title: item.title.trim(),
              description: item.description.trim(),
              fileId: item.fileId,
            },
          ]
        : [],
    ),
    organizations: values.organizations.map(({ name, text }) => ({
      name: name.trim(),
      text: text.trim(),
    })),
    milestones: values.milestones.map(({ year, title, text }) => ({
      year: year.trim(),
      title: title.trim(),
      text: text.trim(),
    })),
    graduates: values.graduates.map(({ name, interest, text, schools }) => ({
      name: name.trim(),
      interest: interest.trim(),
      text: text.trim(),
      schools: splitLines(schools),
    })),
    dayActivities: values.dayActivities.map(({ startTime, title, text }) => ({
      startTime,
      title: title.trim(),
      text: text.trim(),
    })),
    letters: values.letters.map(({ name, needs }) => ({
      name: name.trim(),
      needs: splitLines(needs),
    })),
  }
}
