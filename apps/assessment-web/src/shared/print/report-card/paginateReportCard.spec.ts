// @vitest-environment happy-dom
import { describe, expect, it } from 'vitest'
import { paginateReportCardDocument } from './paginateReportCard'

function mockRect(el: Element, top: number, bottom: number) {
  Object.defineProperty(el, 'getBoundingClientRect', {
    configurable: true,
    value: () => ({
      top,
      bottom,
      left: 0,
      right: 100,
      width: 100,
      height: bottom - top,
      x: 0,
      y: top,
      toJSON: () => ({}),
    }),
  })
}

function mockOffsetHeight(el: Element, height: number) {
  Object.defineProperty(el, 'offsetHeight', {
    configurable: true,
    value: height,
  })
}

describe('paginateReportCardDocument', () => {
  it('moves overflowing p1 score rows into p2 continuation table while preserving rowSpan', () => {
    const doc = document.implementation.createHTMLDocument('report')
    doc.body.innerHTML = `
      <section class="page report p1">
        <table class="scores report-scores">
          <thead><tr><th colspan="2">Mapel</th><th>Nilai</th><th>Cap</th></tr></thead>
          <tbody class="unit">
            <tr><td class="center merged" rowspan="3">1</td><td>PAI</td><td></td><td></td></tr>
            <tr><td>a. Qurdis</td><td>85</td><td>Baik</td></tr>
            <tr><td>b. Fikih</td><td>88</td><td>Baik</td></tr>
          </tbody>
          <tfoot><tr><td colspan="2">Jumlah</td><td>173</td><td></td></tr></tfoot>
        </table>
        <footer class="report-footer"><span>Info</span><span>Halaman <b>1</b></span></footer>
      </section>
      <section class="page report p2">
        <div class="blk"><table class="scores report-scores cont" hidden><thead><tr><th>Mapel</th></tr></thead></table></div>
        <footer class="report-footer"><span>Info</span><span>Halaman <b>2</b></span></footer>
      </section>
    `
    const p1 = doc.querySelector('.p1')!
    const t1 = p1.querySelector('table.report-scores')!
    const footer1 = p1.querySelector('.report-footer')!
    const p2 = doc.querySelector('.p2')!
    const footer2 = p2.querySelector('.report-footer')!

    mockRect(p1, 0, 100)
    mockOffsetHeight(footer1, 10)
    Object.defineProperty(t1, 'getBoundingClientRect', {
      configurable: true,
      value: () => {
        const rowCount = t1.querySelectorAll('tbody tr').length
        return {
          top: 0,
          bottom: rowCount >= 3 ? 95 : 50,
          left: 0,
          right: 100,
          width: 100,
          height: rowCount >= 3 ? 95 : 50,
          x: 0,
          y: 0,
          toJSON: () => ({}),
        }
      },
    })
    mockRect(p2, 0, 100)
    mockOffsetHeight(footer2, 10)
    const blk = p2.querySelector('.blk')!
    mockOffsetHeight(blk, 20)
    mockRect(blk, 0, 40)

    paginateReportCardDocument(doc)

    const t2 = p2.querySelector<HTMLTableElement>('table.cont')!
    expect(t2.hidden).toBe(false)
    expect(t1.querySelectorAll('tbody tr')).toHaveLength(2)
    expect(t2.querySelectorAll('tbody tr')).toHaveLength(1)
    expect(t2.tFoot).not.toBeNull()
    const leadCell = t1.querySelector<HTMLTableCellElement>('tbody tr td')!
    expect(leadCell.rowSpan).toBe(2)
  })

  it('clones an overflow page 3 when p2 blocks exceed footer limit and terminates safely on oversized single block', () => {
    const doc = document.implementation.createHTMLDocument('report')
    doc.body.innerHTML = `
      <section class="page report p2">
        <div class="blk" id="b1"><p>First</p></div>
        <div class="blk" id="b2"><p>Second</p></div>
        <footer class="report-footer"><span>Info</span><span>Halaman <b>2</b></span></footer>
      </section>
    `
    const p2 = doc.querySelector('.p2')!
    const footer = p2.querySelector('.report-footer')!
    const b1 = doc.querySelector('#b1')!
    const b2 = doc.querySelector('#b2')!

    mockRect(p2, 0, 100)
    mockOffsetHeight(footer, 10)
    mockOffsetHeight(b1, 50)
    mockRect(b1, 0, 50)
    mockOffsetHeight(b2, 50)
    Object.defineProperty(b2, 'getBoundingClientRect', {
      configurable: true,
      value: () => ({
        top: b2.parentElement === p2 ? 55 : 0,
        bottom: b2.parentElement === p2 ? 120 : 120,
        left: 0,
        right: 100,
        width: 100,
        height: 65,
        x: 0,
        y: 0,
        toJSON: () => ({}),
      }),
    })

    paginateReportCardDocument(doc)

    const sections = doc.querySelectorAll('section.page')
    expect(sections).toHaveLength(2)
    expect(sections[1].querySelector('#b2')).not.toBeNull()
    expect(sections[1].querySelector('.report-footer b')?.textContent).toBe('3')
  })

  it('respects footer top coordinate inside padded page boundaries when paginating', () => {
    const doc = document.implementation.createHTMLDocument('report')
    doc.body.innerHTML = `
      <section class="page report p2">
        <div class="blk" id="b1"><p>First</p></div>
        <div class="blk" id="b2"><p>Second</p></div>
        <footer class="report-footer"><span>Info</span><span>Halaman <b>2</b></span></footer>
      </section>
    `
    const p2 = doc.querySelector('.p2')!
    const footer = p2.querySelector('.report-footer')!
    const b1 = doc.querySelector('#b1')!
    const b2 = doc.querySelector('#b2')!

    mockRect(p2, 0, 120)
    mockRect(footer, 80, 90)
    mockOffsetHeight(footer, 10)
    mockOffsetHeight(b1, 40)
    mockRect(b1, 10, 50)
    mockOffsetHeight(b2, 30)
    mockRect(b2, 50, 75)

    paginateReportCardDocument(doc)

    const sections = doc.querySelectorAll('section.page')
    expect(sections).toHaveLength(2)
    expect(sections[1].querySelector('#b2')).not.toBeNull()
  })
})
