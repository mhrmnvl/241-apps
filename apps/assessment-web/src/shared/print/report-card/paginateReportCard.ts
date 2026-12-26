function directChildren<T extends Element>(parent: Element, tag: string): T[] {
  const upper = tag.toUpperCase()
  return [...parent.children].filter(
    (child): child is T => child.tagName.toUpperCase() === upper,
  )
}

function firstCell(row: Element | undefined): HTMLTableCellElement | null {
  if (!row) return null
  const cell = [...row.children].find(
    (child) =>
      child.tagName.toUpperCase() === 'TD' ||
      child.tagName.toUpperCase() === 'TH',
  )
  return (cell as HTMLTableCellElement | undefined) ?? null
}

function contentBottomLimit(
  section: HTMLElement,
  footer: HTMLElement | null,
): number {
  if (footer) {
    const footerTop = footer.getBoundingClientRect().top
    if (footerTop > 0) return footerTop - 16
    return section.getBoundingClientRect().bottom - footer.offsetHeight - 16
  }
  return section.getBoundingClientRect().bottom - 16
}

function flowScoreTableOverflow(doc: Document): void {
  doc.querySelectorAll<HTMLElement>('.p1').forEach((p1) => {
    const p2 = p1.nextElementSibling
    const t1 = p1.querySelector<HTMLTableElement>('table.report-scores')
    const t2 = p2?.querySelector<HTMLTableElement>('table.cont')
    if (!t1 || !t2) return
    const footer = p1.querySelector<HTMLElement>('.report-footer')
    const limit = contentBottomLimit(p1, footer)
    const over = () => t1.getBoundingClientRect().bottom > limit
    if (!over()) return
    t2.hidden = false
    const tfoot = directChildren<HTMLElement>(t1, 'tfoot')[0]
    if (tfoot) t2.appendChild(tfoot)

    let guard = 500
    while (over() && guard > 0) {
      guard -= 1
      const bodies1 = directChildren<HTMLTableSectionElement>(t1, 'tbody')
      const last = bodies1[bodies1.length - 1]
      if (!last) break
      const bodies2 = directChildren<HTMLTableSectionElement>(t2, 'tbody')
      const head = bodies2[0]
      const continued = Boolean(head?.dataset.cont)
      const lastRows = directChildren<HTMLTableRowElement>(last, 'tr')
      if (lastRows.length >= 3) {
        const tr = lastRows[lastRows.length - 1]
        const firstLead = firstCell(lastRows[0])
        if (firstLead) firstLead.rowSpan -= 1
        if (continued && head) {
          const headRows = directChildren<HTMLTableRowElement>(head, 'tr')
          const lead = firstCell(headRows[0])
          if (lead && headRows[0]) {
            lead.rowSpan += 1
            head.insertBefore(tr, headRows[0])
            tr.insertBefore(lead, tr.firstChild)
          }
        } else {
          const body = doc.createElement('tbody')
          body.className = 'unit'
          body.dataset.cont = '1'
          const cell = doc.createElement('td')
          cell.className = 'center merged'
          tr.insertBefore(cell, tr.firstChild)
          body.appendChild(tr)
          t2.insertBefore(body, head ?? null)
        }
      } else if (continued && head && lastRows.length === 2) {
        const headRows = directChildren<HTMLTableRowElement>(head, 'tr')
        const headCell = firstCell(headRows[0])
        const span = headCell ? headCell.rowSpan : 1
        headCell?.remove()
        const leadCell = firstCell(lastRows[0])
        if (leadCell) leadCell.rowSpan = span + 2
        head.insertBefore(lastRows[1], headRows[0] ?? null)
        head.insertBefore(lastRows[0], head.firstChild)
        delete head.dataset.cont
        last.remove()
      } else {
        t2.insertBefore(last, head ?? null)
      }
    }
  })
}

function splitTableBlock(
  doc: Document,
  blk: HTMLElement,
  limit: number,
): HTMLElement | null {
  const table = blk.querySelector<HTMLTableElement>('table')
  if (!table) return null
  const bodies = directChildren<HTMLTableSectionElement>(table, 'tbody')
  if (bodies.length !== 1) return null
  const sourceBody = bodies[0]
  if (directChildren<HTMLTableRowElement>(sourceBody, 'tr').length < 2) {
    return null
  }
  const part = blk.cloneNode(false) as HTMLElement
  const heading = blk.querySelector('h3')
  if (heading) part.appendChild(heading.cloneNode(true))
  const copy = table.cloneNode(false) as HTMLTableElement
  for (const child of [...table.children]) {
    const tag = child.tagName.toUpperCase()
    if (tag === 'COLGROUP' || tag === 'THEAD') {
      copy.appendChild(child.cloneNode(true))
    }
  }
  const body = doc.createElement('tbody')
  copy.appendChild(body)
  part.appendChild(copy)
  while (
    directChildren<HTMLTableRowElement>(sourceBody, 'tr').length > 1 &&
    blk.getBoundingClientRect().bottom > limit
  ) {
    const currentRows = directChildren<HTMLTableRowElement>(sourceBody, 'tr')
    body.insertBefore(currentRows[currentRows.length - 1], body.firstChild)
  }
  if (directChildren<HTMLTableRowElement>(sourceBody, 'tr').length < 2) {
    for (const moved of directChildren<HTMLTableRowElement>(body, 'tr')) {
      sourceBody.appendChild(moved)
    }
    return null
  }
  return directChildren<HTMLTableRowElement>(body, 'tr').length > 0
    ? part
    : null
}

function ensureContinuationPage(
  sec: HTMLElement,
  footer: HTMLElement,
): HTMLElement {
  const next = sec.cloneNode(false) as HTMLElement
  next.classList.remove('p1', 'p2')
  const mark = sec.querySelector('.draft-mark')
  if (mark) next.appendChild(mark.cloneNode(true))
  const extra = footer.cloneNode(true) as HTMLElement
  const pageNum = extra.querySelector('b')
  const currentNum = footer.querySelector('b')
  if (pageNum && currentNum) {
    pageNum.textContent = String(Number(currentNum.textContent) + 1)
  }
  next.appendChild(extra)
  sec.parentNode?.insertBefore(next, sec.nextSibling)
  return next
}

function paginateSection(doc: Document, sec: HTMLElement): void {
  const footer = sec.querySelector<HTMLElement>('.report-footer')
  if (!footer) return
  const limit = contentBottomLimit(sec, footer)
  const visibleBlocks = () =>
    [...sec.children].filter(
      (child): child is HTMLElement =>
        child.classList.contains('blk') &&
        (child as HTMLElement).offsetHeight > 0,
    )
  let next: HTMLElement | null = null

  for (let guard = 0; guard < 200; guard += 1) {
    const list = visibleBlocks()
    if (list.length === 0) break
    const last = list[list.length - 1]
    if (last.getBoundingClientRect().bottom <= limit) break
    const part =
      last.getBoundingClientRect().top < limit
        ? splitTableBlock(doc, last, limit)
        : null
    if (!part && list.length === 1) break
    next ??= ensureContinuationPage(sec, footer)
    next.insertBefore(part ?? last, next.firstChild)
  }

  if (next) {
    next.classList.add('p2')
    paginateSection(doc, next)
    next.classList.remove('p2')
  }
}

export function paginateReportCardDocument(doc: Document): void {
  flowScoreTableOverflow(doc)
  doc.querySelectorAll<HTMLElement>('.p2').forEach((sec) => {
    paginateSection(doc, sec)
  })
}
