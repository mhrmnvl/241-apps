import type { Person, PersonGroup } from '../data/samplePeople'
import type {
  EmployeeGroup,
  EmployeeMessage,
  SchoolLeadershipMember,
} from '../types'

const GROUP_LABELS: Record<EmployeeGroup, PersonGroup> = {
  LEADERSHIP: 'Pimpinan',
  EDUCATOR: 'Guru',
  EDUCATION_STAFF: 'Tenaga kependidikan',
}

function personOf(item: EmployeeMessage): Person {
  return {
    id: item.id,
    name: item.name,
    role: item.position ?? '',
    group: item.group ? GROUP_LABELS[item.group] : null,
    message: item.message,
  }
}

export function schoolPeople(
  leadership: SchoolLeadershipMember[],
  messages: EmployeeMessage[],
): Person[] {
  const leaders = new Map<string, Person>()
  for (const { userId, name, positionName } of leadership) {
    const known = leaders.get(userId)
    if (known) known.role += `, ${positionName}`
    else {
      leaders.set(userId, {
        id: userId,
        name: name ?? 'Pimpinan madrasah',
        role: positionName,
        group: 'Pimpinan',
        message: null,
      })
    }
  }
  const rest = messages.map(personOf)
  const first = [...leaders.values()].flatMap((leader) => {
    const place = rest.findIndex(
      ({ name, group }) => group === 'Pimpinan' && name === leader.name,
    )
    return place < 0 ? [leader] : rest.splice(place, 1)
  })
  return [...first, ...rest]
}
