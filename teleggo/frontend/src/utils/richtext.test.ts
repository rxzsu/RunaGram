import { describe, expect, test } from 'bun:test'
import {
  collectCustomEmojiIds,
  emojiSpan,
  escapeHtml,
  formatTextHtml,
  renderLatex,
  renderRichBlocks,
  renderRichText,
  resolveEmojiHtml,
  richMessagePlainText,
} from './richtext'

describe('formatTextHtml', () => {
  test('escapes plain text', () => {
    expect(formatTextHtml('<b>&')).toBe('&lt;b&gt;&amp;')
  })

  test('wraps bold and link entities', () => {
    const html = formatTextHtml('привет example.com', [
      { offset: 0, length: 6, type: { '@type': 'textEntityTypeBold' } },
      { offset: 7, length: 11, type: { '@type': 'textEntityTypeUrl' } },
    ])
    expect(html).toContain('<strong>привет</strong>')
    expect(html).toContain('<a href="https://example.com"')
  })

  test('uses explicit textUrl href', () => {
    const html = formatTextHtml('site', [
      { offset: 0, length: 4, type: { '@type': 'textEntityTypeTextUrl', url: 'https://example.com' } },
    ])
    expect(html).toContain('href="https://example.com"')
  })
})

test('renderLatex outputs KaTeX markup', () => {
  expect(renderLatex('x^2')).toContain('katex')
  expect(renderLatex('\\unknown')).toContain('katex')
})

test('renderRichText handles rich text nodes', () => {
  expect(renderRichText({ '@type': 'richTextBold', text: { '@type': 'richTextPlain', text: 'жирный' } })).toBe('<strong>жирный</strong>')
  expect(renderRichText({ '@type': 'richTexts', texts: [{ '@type': 'richTextPlain', text: 'a' }, { '@type': 'richTextItalic', text: { '@type': 'richTextPlain', text: 'b' } }] })).toBe('a<em>b</em>')
})

test('renderRichBlocks renders math and paragraphs', () => {
  const html = renderRichBlocks([
    { '@type': 'pageBlockParagraph', text: { '@type': 'richTextPlain', text: 'текст' } },
    { '@type': 'pageBlockMathematicalExpression', expression: 'E=mc^2' },
  ])
  expect(html).toContain('<p>текст</p>')
  expect(html).toContain('katex')
})

test('richMessagePlainText flattens blocks', () => {
  const rich = {
    blocks: [
      { '@type': 'pageBlockParagraph', text: { '@type': 'richTextPlain', text: 'одна строка' } },
      { '@type': 'pageBlockParagraph', text: { '@type': 'richTexts', texts: [{ '@type': 'richTextPlain', text: ' вторая' }] } },
    ],
  }
  expect(richMessagePlainText(rich)).toBe('одна строка вторая')
})

test('escapeHtml escapes quotes', () => {
  expect(escapeHtml(`"'`)).toBe('&quot;&#39;')
})

describe('custom emoji', () => {
  test('formatTextHtml turns a custom emoji entity into a placeholder span', () => {
    const text = 'Привет 😀!'
    const emoji = '😀'
    const offset = text.indexOf(emoji)
    const html = formatTextHtml(text, [
      {
        offset,
        length: emoji.length,
        type: { '@type': 'textEntityTypeCustomEmoji', custom_emoji_id: '5368324170671202286' },
      },
    ])
    expect(html).toContain(
      '<span class="rt-emoji" data-emoji-id="5368324170671202286">😀</span>'
    )
    expect(html).toContain('Привет ')
    expect(html).toContain('!')
  })

  test('formatTextHtml keeps surrounding formatting around a custom emoji', () => {
    const text = 'a😀b'
    const html = formatTextHtml(text, [
      // UTF-16 offsets: the emoji takes two code units.
      { offset: 0, length: 4, type: { '@type': 'textEntityTypeBold' } },
      { offset: 1, length: 2, type: { '@type': 'textEntityTypeCustomEmoji', custom_emoji_id: '42' } },
    ])
    // Each entity boundary is wrapped separately, but the bold must not leak
    // past the emoji into the following text.
    expect(html).toBe(
      '<strong>a</strong><strong><span class="rt-emoji" data-emoji-id="42">😀</span></strong><strong>b</strong>'
    )
  })

  test('renderRichText renders richTextCustomEmoji as a placeholder', () => {
    const html = renderRichText({
      '@type': 'richTextCustomEmoji',
      custom_emoji_id: '777',
      alternative_text: '🔥',
    })
    expect(html).toBe('<span class="rt-emoji" data-emoji-id="777">🔥</span>')
  })

  test('collectCustomEmojiIds finds unique ids in order', () => {
    const html = emojiSpan('10', '😀') + ' text ' + emojiSpan('20', '🔥') + emojiSpan('10', '😀', true)
    expect(collectCustomEmojiIds(html)).toEqual(['10', '20'])
    expect(collectCustomEmojiIds('plain text')).toEqual([])
  })

  test('resolveEmojiHtml keeps the fallback glyph until the asset is downloaded', () => {
    const html = emojiSpan('10', '😀')
    expect(resolveEmojiHtml(html, {})).toBe(html)
  })

  test('resolveEmojiHtml upgrades placeholders to image, video and TGS markup', () => {
    const html = emojiSpan('1', '😀') + emojiSpan('2', '🎬') + emojiSpan('3', '🔥')
    const resolved = resolveEmojiHtml(html, {
      '1': { url: '/tdmedia/?path=a.webp', kind: 'image' },
      '2': { url: '/tdmedia/?path=b.webm', kind: 'video' },
      '3': { url: '/tdmedia/?path=c.tgs', kind: 'tgs' },
    })
    expect(resolved).toContain('<img src="/tdmedia/?path=a.webp" alt="😀" draggable="false">')
    expect(resolved).toContain('<video src="/tdmedia/?path=b.webm" autoplay loop muted playsinline></video>')
    expect(resolved).toContain('data-tgs-src="/tdmedia/?path=c.tgs"')
    expect(resolved).not.toContain('data-emoji-id=')
  })

  test('resolveEmojiHtml keeps the big modifier for animated emoji messages', () => {
    const resolved = resolveEmojiHtml(emojiSpan('5', '😀', true), {
      '5': { url: '/tdmedia/?path=big.webm', kind: 'video' },
    })
    expect(resolved).toContain('class="rt-emoji rt-emoji-big"')
  })
})
