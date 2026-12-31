export function unbroken(name: string): string {
  return name.replaceAll('-', '-\u2060')
}

export const SCHOOL_NAME = unbroken('MTs Persis 241 Al-Ikhlash')
export const SHORT_SCHOOL_NAME = 'MTs Persis 241'
