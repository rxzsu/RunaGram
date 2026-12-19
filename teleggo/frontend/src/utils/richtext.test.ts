import { describe, expect, test } from 'bun:test'
import {
  collectCustomEmojiIds,
  emojiSpan,
  ensureKatex,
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

test('renderLatex outputs KaTeX markup', async () => {
  await ensureKatex()
  expect(renderLatex('x^2')).toContain('katex')
  expect(renderLatex('\\unknown')).toContain('katex')
})

test('renderRichText handles rich text nodes', () => {
  expect(renderRichText({ '@type': 'richTextBold', text: { '@type': 'richTextPlain', text: 'жирный' } })).toBe('<strong>жирный</strong>')
  expect(renderRichText({ '@type': 'richTexts', texts: [{ '@type': 'richTextPlain', text: 'a' }, { '@type': 'richTextItalic', text: { '@type': 'richTextPlain', text: 'b' } }] })).toBe('a<em>b</em>')
})

test('renderRichBlocks renders math and paragraphs', async () => {
  await ensureKatex()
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

describe('richtext: extra coverage', () => {
  test('formatTextHtml applies text formatting entities', () => {
    const text = 'abcde'
    const wrap = (type: any, length = 5) =>
      formatTextHtml(text, [{ offset: 0, length, type }])
    expect(wrap({ '@type': 'textEntityTypeUnderline' })).toBe('<u>abcde</u>')
    expect(wrap({ '@type': 'textEntityTypeStrikethrough' })).toBe('<s>abcde</s>')
    expect(wrap({ '@type': 'textEntityTypeSpoiler' })).toBe('<span class="rt-spoiler">abcde</span>')
    expect(wrap({ '@type': 'textEntityTypeCode' })).toBe('<code>abcde</code>')
    expect(wrap({ '@type': 'textEntityTypePre' })).toBe('<pre><code>abcde</code></pre>')
    expect(wrap({ '@type': 'textEntityTypePreCode', language: 'js' })).toBe(
      '<pre><code class="language-js">abcde</code></pre>'
    )
    expect(wrap({ '@type': 'textEntityTypeBlockQuote' })).toBe('<blockquote>abcde</blockquote>')
  })

  test('formatTextHtml builds mention, hashtag, email, phone and bot command links', () => {
    const link = (text: string, type: any) =>
      formatTextHtml(text, [{ offset: 0, length: text.length, type }])
    expect(link('@user', { '@type': 'textEntityTypeMention' })).toBe(
      '<a href="https://t.me/user" target="_blank" rel="noopener noreferrer">@user</a>'
    )
    expect(link('#tag', { '@type': 'textEntityTypeHashtag' })).toBe(
      '<a href="https://t.me/hashtag/tag" target="_blank" rel="noopener noreferrer">#tag</a>'
    )
    expect(link('a@b.ru', { '@type': 'textEntityTypeEmailAddress' })).toBe(
      '<a href="mailto:a@b.ru" target="_blank" rel="noopener noreferrer">a@b.ru</a>'
    )
    expect(link('+7 999 123', { '@type': 'textEntityTypePhoneNumber' })).toBe(
      '<a href="tel:+7999123" target="_blank" rel="noopener noreferrer">+7 999 123</a>'
    )
    expect(link('/start arg', { '@type': 'textEntityTypeBotCommand' })).toBe(
      '<a href="https://t.me/?start=start" target="_blank" rel="noopener noreferrer">/start arg</a>'
    )
  })

  test('formatTextHtml never links unsafe urls', () => {
    expect(
      formatTextHtml('javascript:alert(1)', [
        { offset: 0, length: 19, type: { '@type': 'textEntityTypeUrl' } },
      ])
    ).toBe('javascript:alert(1)')
    expect(
      formatTextHtml('click', [
        { offset: 0, length: 5, type: { '@type': 'textEntityTypeTextUrl', url: 'javascript:alert(1)' } },
      ])
    ).toBe('click')
  })

  test('formatTextHtml supports t.me links and entity offset clamping', () => {
    expect(
      formatTextHtml('tg://resolve?domain=test', [
        { offset: 0, length: 100, type: { '@type': 'textEntityTypeUrl' } },
      ])
    ).toContain('href="tg://resolve?domain=test"')
    // Entities outside the text bounds are ignored without throwing.
    expect(
      formatTextHtml('hi', [
        { offset: -5, length: 2, type: { '@type': 'textEntityTypeBold' } },
        { offset: 50, length: 2, type: { '@type': 'textEntityTypeItalic' } },
      ])
    ).toBe('hi')
  })

  test('renderRichText handles inline formatting and links', () => {
    const plain = (text: string) => ({ '@type': 'richTextPlain', text })
    expect(renderRichText({ '@type': 'richTextUnderline', text: plain('u') })).toBe('<u>u</u>')
    expect(renderRichText({ '@type': 'richTextStrikethrough', text: plain('s') })).toBe('<s>s</s>')
    expect(renderRichText({ '@type': 'richTextSpoiler', text: plain('sp') })).toBe(
      '<span class="rt-spoiler">sp</span>'
    )
    expect(renderRichText({ '@type': 'richTextMarked', text: plain('m') })).toBe('<mark>m</mark>')
    expect(renderRichText({ '@type': 'richTextSubscript', text: plain('2') })).toBe('<sub>2</sub>')
    expect(renderRichText({ '@type': 'richTextSuperscript', text: plain('3') })).toBe('<sup>3</sup>')
    expect(renderRichText({ '@type': 'richTextFixed', text: plain('c') })).toBe('<code>c</code>')
    expect(renderRichText({ '@type': 'richTextIcon' })).toBe('')
    expect(
      renderRichText({ '@type': 'richTextDateTime', text: plain('12:00') })
    ).toBe('12:00')
    expect(renderRichText(null)).toBe('')
  })

  test('renderRichText builds mention, hashtag, url, email and phone links', () => {
    const plain = (text: string) => ({ '@type': 'richTextPlain', text })
    expect(renderRichText({ '@type': 'richTextMention', username: '@bob', text: plain('Bob') })).toBe(
      '<a href="https://t.me/bob">Bob</a>'
    )
    expect(renderRichText({ '@type': 'richTextHashtag', hashtag: 'tag', text: plain('#tag') })).toBe(
      '<a href="https://t.me/hashtag/tag">#tag</a>'
    )
    expect(
      renderRichText({ '@type': 'richTextUrl', url: 'https://example.com', text: plain('site') })
    ).toBe('<a href="https://example.com" target="_blank" rel="noopener noreferrer">site</a>')
    expect(
      renderRichText({ '@type': 'richTextUrl', url: 'javascript:alert(1)', text: plain('bad') })
    ).toBe('<a href="#" target="_blank" rel="noopener noreferrer">bad</a>')
    expect(
      renderRichText({ '@type': 'richTextEmailAddress', email_address: 'a@b.ru', text: plain('mail') })
    ).toBe('<a href="mailto:a@b.ru">mail</a>')
    expect(
      renderRichText({ '@type': 'richTextPhoneNumber', phone_number: '+7 999', text: plain('call') })
    ).toBe('<a href="tel:+7999">call</a>')
    expect(
      renderRichText({ '@type': 'richTextReferenceLink', url: 'https://t.me/x', text: plain('ref') })
    ).toBe('<a href="https://t.me/x">ref</a>')
  })

  test('renderRichText renders math and diff nodes', async () => {
    await ensureKatex()
    const math = renderRichText({
      '@type': 'richTextMathematicalExpression',
      expression: 'a+b',
    })
    expect(math).toContain('katex')
    expect(
      renderRichText({
        '@type': 'richTextDiff',
        text: { '@type': 'richTextPlain', text: 'new' },
        old_text: { '@type': 'richTextPlain', text: 'old' },
      })
    ).toBe('new<del>old</del>')
  })

  test('renderRichBlocks renders headings, quotes, lists and tables', () => {
    const plain = (text: string) => ({ '@type': 'richTextPlain', text })
    expect(renderRichBlocks([{ '@type': 'pageBlockTitle', title: plain('T') }])).toBe('<h2>T</h2>')
    expect(renderRichBlocks([{ '@type': 'pageBlockSubtitle', subtitle: plain('S') }])).toBe('<h3>S</h3>')
    expect(renderRichBlocks([{ '@type': 'pageBlockHeader', header: plain('H') }])).toBe('<h3>H</h3>')
    expect(renderRichBlocks([{ '@type': 'pageBlockSubheader', subheader: plain('SH') }])).toBe('<h4>SH</h4>')
    expect(renderRichBlocks([{ '@type': 'pageBlockSectionHeading', text: plain('Sec') }])).toBe('<h4>Sec</h4>')
    expect(renderRichBlocks([{ '@type': 'pageBlockKicker', kicker: plain('K') }])).toBe(
      '<p class="rt-muted">K</p>'
    )
    expect(renderRichBlocks([{ '@type': 'pageBlockFooter', footer: plain('F') }])).toBe(
      '<p class="rt-muted">F</p>'
    )
    expect(renderRichBlocks([{ '@type': 'pageBlockDivider' }])).toBe('<hr />')
    expect(
      renderRichBlocks([
        {
          '@type': 'pageBlockPreformatted',
          language: 'go',
          text: plain('package main'),
        },
      ])
    ).toBe('<pre><code class="language-go">package main</code></pre>')
    expect(
      renderRichBlocks([
        {
          '@type': 'pageBlockBlockQuote',
          blocks: [{ '@type': 'pageBlockParagraph', text: plain('quote') }],
          credit: plain('author'),
        },
      ])
    ).toBe('<blockquote><p>quote</p>author</blockquote>')
    expect(
      renderRichBlocks([
        { '@type': 'pageBlockPullQuote', text: plain('pull'), credit: plain('src') },
      ])
    ).toBe('<blockquote>pullsrc</blockquote>')
    expect(
      renderRichBlocks([
        {
          '@type': 'pageBlockList',
          items: [{ label: '1.', blocks: [{ '@type': 'pageBlockParagraph', text: plain('item') }] }],
        },
      ])
    ).toBe('<ul><li><span class="rt-list-label">1.</span><p>item</p></li></ul>')
    expect(
      renderRichBlocks([
        {
          '@type': 'pageBlockTable',
          cells: [[{ text: plain('H'), is_header: true }, { text: plain('C') }]],
        },
      ])
    ).toBe('<table><tbody><tr><td class="rt-header-cell">H</td><td>C</td></tr></tbody></table>')
    expect(
      renderRichBlocks([
        { '@type': 'pageBlockCover', cover: { '@type': 'pageBlockParagraph', text: plain('cover') } },
      ])
    ).toBe('<p>cover</p>')
    expect(renderRichBlocks([{ '@type': 'unknownBlock', caption: { text: plain('cap') } }])).toBe(
      '<p>cap</p>'
    )
    expect(renderRichBlocks([{ '@type': 'unknownBlock' }])).toBe('')
    expect(renderRichBlocks(undefined)).toBe('')
  })

  test('richMessagePlainText reads nested blocks, items, math and custom emoji', () => {
    const text = richMessagePlainText({
      blocks: [
        { '@type': 'pageBlockTitle', title: { '@type': 'richTextPlain', text: 'Title' } },
        {
          '@type': 'pageBlockList',
          items: [
            {
              blocks: [
                {
                  '@type': 'pageBlockParagraph',
                  text: { '@type': 'richTextCustomEmoji', alternative_text: '😀' },
                },
              ],
            },
          ],
        },
        { '@type': 'pageBlockMathematicalExpression', expression: 'x+y' },
        {
          '@type': 'pageBlockBlockQuote',
          blocks: [{ '@type': 'pageBlockParagraph', text: { '@type': 'richTextPlain', text: 'quote' } }],
        },
      ],
    })
    expect(text).toBe('Title 😀 x+y quote')
    expect(richMessagePlainText(undefined)).toBe('')
  })

  test('resolveEmojiHtml returns html without placeholders unchanged', () => {
    expect(resolveEmojiHtml('<p>plain</p>', {})).toBe('<p>plain</p>')
    expect(resolveEmojiHtml('', { '1': { url: 'x', kind: 'image' } })).toBe('')
  })

  test('renderLatex supports display mode', async () => {
    await ensureKatex()
    expect(renderLatex('x^2', true)).toContain('katex-display')
    expect(renderLatex('', false)).toContain('katex')
  })
})
