export function unbroken(name: string): string {
  return name.replaceAll('-', '-\u2060')
}
