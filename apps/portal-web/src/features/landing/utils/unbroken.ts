export function unbroken(name: string): string {
  return name.replaceAll('-', '-\u2060')
}

export function schoolNameLines(name: string): string {
  return unbroken(name).replace(
    /Madrasah Tsanawiyah|Persis 241 (?=Al)/g,
    (part) => part.replaceAll(' ', '\u00a0'),
  )
}

export const SCHOOL_NAME = unbroken('MTs Persis 241 Al-Ikhlash')
export const SHORT_SCHOOL_NAME = 'MTs Persis 241'
