import { describe, expect, it } from 'vitest'
import { SAMPLE_CLUBS } from '@/features/school-profile/utils/activityExamples'
import { clubPicture } from './clubPicture'

describe('clubPicture', () => {
  it('gives each club the drawing of what it does', () => {
    expect(
      Object.fromEntries(
        SAMPLE_CLUBS.map((club) => [club.id, clubPicture(club)]),
      ),
    ).toEqual({
      pramuka: 'flag',
      tahfidz: 'book',
      futsal: 'ball',
      silat: 'star',
      panahan: 'target',
      hadroh: 'drum',
      kaligrafi: 'pen',
      robotik: 'robot',
      english: 'voice',
      jurnalistik: 'camera',
    })
  })

  it.each(['Arabic Club', 'English Club', 'Nahwu', 'Shorof'])(
    'draws a speech bubble for %s',
    (name) => {
      expect(clubPicture({ id: '1', name, description: '' })).toBe('voice')
    },
  )

  it('reads the description only when the name says nothing', () => {
    expect(
      clubPicture({ id: '1', name: 'Klub sore', description: 'Latihan voli.' }),
    ).toBe('ball')
    expect(
      clubPicture({ id: '2', name: 'Futsal', description: 'Ada debat juga.' }),
    ).toBe('ball')
  })
})
