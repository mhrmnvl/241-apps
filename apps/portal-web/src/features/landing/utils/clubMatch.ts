export interface Club {
  id: string
  name: string
  description: string
  times?: string[]
}

const INTEREST_WORDS: [string, RegExp][] = [
  [
    'Olahraga',
    /\b(?:olahraga|futsal|voli|basket|badminton|bulu tangkis|silat|karate|bela diri|panah(?:an)?|atletik|(?:be)?renang|(?:sepak )?bola(?!\s+mata))\b/i,
  ],
  [
    'Seni',
    /\b(?:seni|hadr[ao]h|marawis|nasyid|kaligrafi|angklung|teater|musik(?:al)?|(?:meng)?gambar|desain|foto(?:grafi)?|video(?:grafi)?|film)\b/i,
  ],
  [
    "Al-Qur'an",
    /(?:\b(?:tahfi(?:dz?|zh)|tilawah|qiro(?:ah)?|qira(?:ah|’ah|'ah)|kaligrafi)\b|\b(?:al[ -]?)?qur['’]?an\b)/i,
  ],
  [
    'Alam terbuka',
    /\b(?:pramuka|pe[n]?cinta alam|(?:ber|per)?kemah(?:an)?|(?:ber|per)?kebun(?:an)?|palang merah|pmr)\b/i,
  ],
  [
    'Sains',
    /\b(?:sains|robot(?:ik|ika)?|komputer|(?:pe|me)mrogram(?:an)?|program(?:er|mer)|matematika|ipa)\b/i,
  ],
  [
    'Bahasa',
    /\b(?:bahasa(?!\s+pemrograman\b)|english|arab(?:ic)?|nahwu|shorof|pidato|(?:ber)?debat|jurnalis(?:tik)?|menulis)\b/i,
  ],
]

export function clubInterests(club: Club): string[] {
  const text = `${club.name} ${club.description}`
  return INTEREST_WORDS.filter(([, words]) => words.test(text)).map(
    ([interest]) => interest,
  )
}

export function interestsOf(clubs: Club[]): string[] {
  const present = new Set(clubs.flatMap(clubInterests))
  return INTEREST_WORDS.map(([interest]) => interest).filter((interest) =>
    present.has(interest),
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
