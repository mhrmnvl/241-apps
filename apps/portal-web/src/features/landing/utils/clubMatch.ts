import type { Club } from '../data/sampleActivities'

const INTEREST_WORDS: [string, RegExp][] = [
  [
    'Olahraga',
    /futsal|voli|basket|badminton|bulu tangkis|silat|karate|bela diri|panah|atletik|renang|bola/i,
  ],
  [
    'Seni',
    /seni|hadroh|marawis|nasyid|kaligrafi|angklung|teater|musik|gambar|desain|foto|video|film/i,
  ],
  ["Al-Qur'an", /tahfi|tilawah|qiro|qur.?an|kaligrafi/i],
  ['Alam terbuka', /pramuka|pecinta alam|kemah|kebun|palang merah|\bpmr\b/i],
  ['Sains', /sains|robot|komputer|program|matematika|\bipa\b/i],
  [
    'Bahasa',
    /bahasa|english|\barab|nahwu|shorof|pidato|debat|jurnalis|menulis/i,
  ],
]

export const CLUB_INTERESTS = INTEREST_WORDS.map(([interest]) => interest)

export function clubInterests(club: Club): string[] {
  const text = `${club.name} ${club.description}`
  return INTEREST_WORDS.filter(([, words]) => words.test(text)).map(
    ([interest]) => interest,
  )
}

export function matchClubs(clubs: Club[], picked: string[]): Club[] {
  if (picked.length === 0) return clubs
  return clubs
    .map((club) => ({
      club,
      matches: clubInterests(club).filter((item) => picked.includes(item))
        .length,
    }))
    .filter(({ matches }) => matches > 0)
    .sort((a, b) => b.matches - a.matches)
    .map(({ club }) => club)
}
