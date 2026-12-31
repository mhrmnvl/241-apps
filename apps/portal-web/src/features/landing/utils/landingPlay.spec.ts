import { describe, expect, it } from 'vitest'
import { SAMPLE_CLUBS } from '@/features/school-profile/utils/activityExamples'
import { QUIZ_QUESTIONS } from '../data/quizQuestions'
import { SAMPLE_DAY } from '@/features/school-profile/utils/dayExamples'
import { clubInterests, matchClubs } from './clubMatch'
import {
  activityAt,
  clockText,
  DAY_END,
  DAY_START,
  nightLevel,
  skyColor,
  sunPosition,
} from './dayScene'
import { createDeck } from './memoryDeck'
import { addMonths, monthDays } from './monthDays'
import {
  emailQuestionUrl,
  questionText,
  whatsAppQuestionUrl,
} from './questionLinks'

describe('day scene', () => {
  it('shows the activity that started last', () => {
    expect(activityAt(SAMPLE_DAY, 419)?.title).toBe('Tiba di gerbang')
    expect(activityAt(SAMPLE_DAY, 420)?.title).toBe('Tadarus pagi')
    expect(activityAt(SAMPLE_DAY, DAY_END)?.title).toBe('Malam mabit')
    expect(activityAt([], 420)).toBeUndefined()
  })

  it('writes the time with two digits', () => {
    expect(clockText(DAY_START)).toBe('05.00')
    expect(clockText(765)).toBe('12.45')
  })

  it('is dark at both ends and light at noon', () => {
    expect(nightLevel(DAY_START)).toBe(1)
    expect(nightLevel(720)).toBe(0)
    expect(nightLevel(DAY_END)).toBe(1)
    expect(skyColor(DAY_START)).toBe('rgb(18 38 79)')
    expect(skyColor(DAY_END)).toBe('rgb(18 38 79)')
    expect(skyColor(720)).toBe('rgb(191 212 245)')
  })

  it('moves the sun from left to right, highest around noon', () => {
    const morning = sunPosition(420)
    const noon = sunPosition(712)
    const evening = sunPosition(1000)
    expect(morning.left).toBeLessThan(noon.left)
    expect(noon.left).toBeLessThan(evening.left)
    expect(noon.top).toBeLessThan(morning.top)
    expect(noon.top).toBeLessThan(evening.top)
  })
})

describe('club match', () => {
  it('finds an interest for every sample club', () => {
    expect(
      SAMPLE_CLUBS.filter((club) => clubInterests(club).length === 0),
    ).toEqual([])
  })

  it('reads the interest from the name or the description', () => {
    const club = { id: '1', name: 'Regu Elang', description: 'Latihan pramuka' }
    expect(clubInterests(club)).toEqual(['Alam terbuka'])
  })

  it.each([
    ['Arabic Club', 'Bahasa'],
    ['English Club', 'Bahasa'],
    ['Nahwu', 'Bahasa'],
    ['Shorof', 'Bahasa'],
    ['Futsal', 'Olahraga'],
    ['Karate', 'Olahraga'],
    ['Panahan', 'Olahraga'],
    ['Silat', 'Olahraga'],
    ['Multimedia Fotografi', 'Seni'],
    ['Multimedia Videografi', 'Seni'],
  ])('knows the interest of %s from its name alone', (name, interest) => {
    expect(clubInterests({ id: '1', name, description: '' })).toEqual([
      interest,
    ])
  })

  it.each([
    ['Futsal', 'Latihan setiap Senin. Program unggulan.', ['Olahraga']],
    [
      'Karya Ilmiah',
      'Membuat gambaran gerak bola mata dan pembuluh darah.',
      [],
    ],
    [
      'Pramuka',
      'Program kerja perkebunan dan kegiatan di perkemahan.',
      ['Alam terbuka'],
    ],
    ['Bola Voli', 'Latihan permainan bola voli.', ['Olahraga']],
    ['Menggambar', 'Membuat gambar dan pemrograman visual.', ['Seni', 'Sains']],
    ['Pencak Silat', 'Seni bela diri.', ['Olahraga', 'Seni']],
    ['Koperasi', 'Program beasiswa, silaturahmi, dan ikon komputerisasi.', []],
    ['Pemrograman', 'Belajar bahasa pemrograman.', ['Sains']],
    ['Rohis', 'Menghafal Alquran.', ["Al-Qur'an"]],
  ])(
    'matches real interests rather than substrings for %s',
    (name, description, interests) => {
      expect(clubInterests({ id: '1', name, description })).toEqual(interests)
    },
  )

  it('puts the club with the most matches first and drops the rest', () => {
    const clubs = [
      { id: 'a', name: 'Futsal', description: '' },
      { id: 'b', name: 'Robotik', description: '' },
      { id: 'c', name: 'Pencak silat', description: 'Seni bela diri' },
    ]
    expect(matchClubs(clubs, ['Olahraga', 'Seni']).map((c) => c.id)).toEqual([
      'c',
      'a',
    ])
    expect(matchClubs(clubs, []).map((c) => c.id)).toEqual(['a', 'b', 'c'])
    expect(matchClubs(clubs, ['Bahasa'])).toEqual([])
  })
})

describe('memory deck', () => {
  it('holds every symbol twice under its own id', () => {
    const deck = createDeck(['a', 'b', 'c'])
    expect(deck.map((card) => card.symbol).sort()).toEqual([
      'a',
      'a',
      'b',
      'b',
      'c',
      'c',
    ])
    expect(new Set(deck.map((card) => card.id)).size).toBe(6)
  })

  it('changes the order with the random numbers', () => {
    const symbols = (random: number) =>
      createDeck(['a', 'b', 'c'], () => random).map((card) => card.symbol)
    expect(symbols(0)).not.toEqual(symbols(0.999))
  })
})

describe('month days', () => {
  it('starts the week on Monday and ends on the last day', () => {
    const february = monthDays(2027, 2)
    expect(february[0]).toBe('2027-02-01')
    expect(february).toHaveLength(28)
    const leap = monthDays(2028, 2)
    expect(leap.slice(0, 2)).toEqual([null, '2028-02-01'])
    expect(leap.at(-1)).toBe('2028-02-29')
  })

  it('crosses the turn of the year in both directions', () => {
    expect(addMonths(2026, 12, 1)).toEqual({ year: 2027, month: 1 })
    expect(addMonths(2026, 1, -1)).toEqual({ year: 2025, month: 12 })
  })
})

describe('question to the school', () => {
  const question = { name: '', topic: 'PPDB', message: 'Kapan dibuka?' }

  it('names the sender only when there is one', () => {
    expect(questionText(question)).toBe(
      "Assalamu'alaikum. Saya ingin bertanya tentang PPDB.\n\nKapan dibuka?",
    )
    expect(questionText({ ...question, name: ' Budi ' })).toContain(
      'Saya Budi, ingin bertanya tentang PPDB.',
    )
  })

  it('opens WhatsApp only for a mobile number', () => {
    expect(whatsAppQuestionUrl('0812-3456-789', question)).toMatch(
      /^https:\/\/wa\.me\/628123456789\?text=Assalamu/,
    )
    expect(whatsAppQuestionUrl('+62 812 3456 789', question)).toContain(
      'wa.me/628123456789?',
    )
    expect(whatsAppQuestionUrl('022-123456', question)).toBeNull()
    expect(whatsAppQuestionUrl(null, question)).toBeNull()
  })

  it('writes the email with a subject and refuses a broken address', () => {
    expect(emailQuestionUrl('info@example.org', question)).toMatch(
      /^mailto:info@example\.org\?subject=Pertanyaan%20tentang%20PPDB&body=/,
    )
    expect(
      emailQuestionUrl('info@example.org?cc=x@example.org', question),
    ).toBeNull()
    expect(emailQuestionUrl('', question)).toBeNull()
  })
})

describe('quiz questions', () => {
  it('offers the right answer once among different choices', () => {
    for (const { choices, answer } of QUIZ_QUESTIONS) {
      expect(new Set(choices).size).toBe(choices.length)
      expect(choices).toContain(answer)
    }
  })
})
