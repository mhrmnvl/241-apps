const CODES = new Map(
  'A.- B-... C-.-. D-.. E. F..-. G--. H.... I.. J.--- K-.- L.-.. M-- N-. O--- P.--. Q--.- R.-. S... T- U..- V...- W.-- X-..- Y-.-- Z--.. 0----- 1.---- 2..--- 3...-- 4....- 5..... 6-.... 7--... 8---.. 9----.'
    .split(' ')
    .map((item) => [item.slice(0, 1), item.slice(1)]),
)

export function toMorse(text: string): string {
  return text
    .toUpperCase()
    .split(/\s+/)
    .map((word) =>
      [...word].flatMap((letter) => CODES.get(letter) ?? []).join(' '),
    )
    .filter(Boolean)
    .join(' / ')
}

export function morseSignals(code: string) {
  return (code.match(/[.-]+| \/ | /g) ?? []).flatMap((part) => {
    if (part === ' / ') return [{ isOn: false, units: 7 }]
    if (part === ' ') return [{ isOn: false, units: 3 }]
    return [...part].flatMap((sign, index) => [
      ...(index > 0 ? [{ isOn: false, units: 1 }] : []),
      { isOn: true, units: sign === '.' ? 1 : 3 },
    ])
  })
}
