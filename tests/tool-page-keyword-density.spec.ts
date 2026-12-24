import { test, expect, fillLarge } from './fixtures';

const url = '/tools/keyword-density/';
const out = '#tool-output';

// 10 uses in 500 words are 2%: worked example of abacktools.com.
test('keyword-density: exact result, limits and options', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await fillLarge(page, '#in-text', 'seo filler. '.repeat(10) + 'filler. '.repeat(480));
  await expect(result).toContainText('Words: 500 (2 different), read as plain text', { timeout: 15000 });
  await page.fill('#in-keyword', 'seo');
  await expect(result).toContainText('Keyword: seo');
  expect(await result.textContent()).toBe(
    [
      'Keyword: seo',
      'Verdict: within 0.5% to 3%',
      'Density: 2% (10 uses in 500 words)',
      'In range at this length: 3 to 15 uses',
      'First use: word 1',
      '',
      'Words: 500 (2 different), read as plain text',
      '',
      'Words',
      '  490   98.00%  filler',
      '   10    2.00%  seo',
      '',
      '2-word phrases',
      '   10    2.00%  seo filler',
      '',
      '3-word phrases: none used 2 times or more',
    ].join('\n'),
  );
  await page.fill('#in-max_density', '1.9');
  await expect(result).toContainText('Verdict: over-optimized, above 1.9%');
  await page.fill('#in-max_density', '5');
  await page.fill('#in-min_density', '2.1');
  await expect(result).toContainText('Verdict: under-optimized, below 2.1%');
  await page.fill('#in-min_density', '6');
  await expect(result).toContainText('larger than max_density');
  await page.fill('#in-min_density', '');
  await page.fill('#in-min_count', '11');
  await expect(result).toContainText('2-word phrases: none used 11 times or more');
  await page.fill('#in-max_phrase', '1');
  await expect(result).not.toContainText('2-word phrases');
  await page.fill('#in-top', '101');
  await expect(result).toContainText('from 1 to 100');
});

// npm yoastseo 3.7.0 finds "can not" 3 times and "the people" 3 times in the Gettysburg Address.
test('keyword-density: deep link, stop words and languages', async ({ page }) => {
  const text = 'We can not dedicate, we can not consecrate, we can not hallow. Of the people, by the people, for the people.';
  await page.goto(`${url}?${new URLSearchParams({ text, keyword: 'can not, the people', language: 'none' })}`);
  const result = page.locator(out);
  await expect(result).toContainText('Keyword: can not', { timeout: 15000 });
  await expect(result).toContainText('(3 uses in 21 words)');
  await expect(result).toContainText('    3   14.29%  can not');
  await page.selectOption('#in-language', 'english');
  await expect(result).not.toContainText('14.29%  can not');
  for (const language of ['spanish', 'german', 'portuguese', 'dutch', 'russian']) {
    await page.selectOption('#in-language', language);
    await expect(result).toContainText('14.29%  can not');
  }
  await page.fill('#in-text', "L'eau et l’eau. Un'altra un'altra.");
  for (const [language, term] of [['french', 'eau'], ['italian', 'altra']]) {
    await page.selectOption('#in-language', language);
    await expect(result).toContainText(`%  ${term}`);
  }
});

test('keyword-density: the examples for the CLI and the link work', async ({ page }) => {
  await page.goto(url);
  await expect(page.locator('.tool-cli-code').first()).toContainText('gizza tool keyword-density');
  const link = (await page.locator('.tool-cli-code').filter({ hasText: /\/tools\/.*\?/ }).textContent()) ?? '';
  await page.goto(link.trim().slice(link.trim().indexOf('/tools/')));
  await expect(page.locator(out)).toContainText('Keyword: standing desk\nVerdict: over-optimized, above 3%\nDensity: 16.67% (3 uses in 18 words)', { timeout: 15000 });
});

test('keyword-density: example chips replace each other', async ({ page }) => {
  await page.goto(url);
  // npm yoastseo 3.7.0: 121 words, 6 uses, 4.96%.
  for (const [name, texts] of [
    ['Keyword used too often', ['Verdict: over-optimized, above 3%', 'Density: 4.96% (6 uses in 121 words)', 'Share of all words: 9.92%', 'In range at this length: 1 to 3 uses']],
    // npm yoastseo 3.7.0: 54 words, 4 and 2 uses, 7.41% and 3.70%.
    ['HTML page, two keywords', ['Density: 7.41% (4 uses in 54 words)', 'In title: yes, meta description: no, H1: yes', 'Density: 3.7% (2 uses in 54 words)', 'read as HTML', 'Not counted: 1 place where punctuation']],
    ['Only the tables, every word', ['read as plain text', '%  we can not', '%  the people']],
  ] as [string, string[]][]) {
    await page.getByRole('button', { name, exact: true }).click();
    for (const text of texts) await expect(page.locator(out)).toContainText(text, { timeout: 15000 });
  }
});

test('keyword-density: two readings are refused or named', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [text, keyword, expected] of [
    ['Pizza in New York, NY.', 'New York, NY', 'read as two keywords'],
    ['Pizza in New York, NY.', '"New York, NY"', '(1 use in 5 words)'],
    ['A 1,500 calorie diet', '1,500 calorie', '(1 use in 4 words)'],
    ['Ecommerce and e commerce', 'e-commerce', 'Other forms, not counted: ecommerce (1)'],
    ['One running shoe, two running shoes', 'running shoe', 'Other forms, not counted: running shoes (1)'],
    ['Running, shoes off', 'running shoes', 'Not counted: 1 place'],
    ['running\nshoes', 'running shoes', 'over a line break'],
    ['The US told us', 'US', 'Capitals are ignored: "us"'],
    ['Learn C, C++ and C#', 'C++', '(1 use in 5 words)'],
    ['Use a <title> tag', 'title', 'Set format to html'],
    ['https://example.com/shoes', 'shoes', 'pages are not fetched'],
    ['我喜欢喝咖啡。咖啡很好喝。', '咖啡', 'Put spaces between the words'],
    ['Café 😀 cafe\u0301', 'café', '(2 uses in 2 words)'],
    ['a b', '!?', 'no letters or digits'],
    ['Results of 2024 and 2025', '2024,2025', '"2024,2025" was read as several keywords'],
    ['One hundred', '100,200', '"100,200" was read as one number'],
    ['Pizza in New York, NY.', '"New York, NY', 'quotation mark without a partner'],
    // Python: re.findall(r"\bwin[ -]win\b", text.lower()) finds 1.
    ['It is a win. Win-win deals are good for all.', 'win-win', '(1 use in 11 words)'],
    ['<h5> is a small heading', 'heading', 'Set format to text'],
    ['Mehr lesen &rarr;', 'lesen', 'HTML codes such as &rarr;'],
  ]) {
    await page.fill('#in-keyword', keyword);
    await page.fill('#in-text', text);
    await expect(result).toContainText(expected, { timeout: 15000 });
  }
  await page.fill('#in-keyword', '');
  await page.fill('#in-text', '<b>big</b>');
  await expect(result).toContainText('read as HTML');
  await page.selectOption('#in-format', 'text');
  await expect(result).toContainText('Words: 3 (2 different), read as plain text');
  await page.selectOption('#in-format', 'html');
  await expect(result).toContainText('Words: 1 (1 different), read as HTML');
});

// The browser is the reference: the words of innerText.
test('keyword-density: HTML has the words that the browser shows', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [html, words] of [
    ['<p>Mehr lesen &rarr;</p><p>Weiter &rarr;</p><p>Alle Schuhe &rarr;</p><p>&bdquo;Schuhe&ldquo; sind gut.</p>', 8],
    ['<h5>Apple pie</h5><h6>apple</h6>', 3],
    ['<blockquote>Apple pie</blockquote>', 2],
    ['Apple pie<br>apple<br>pear', 4],
    ['<p>&lsaquo;one&rsaquo; don&#146;t &check; &#0; &#x110000; &copy 2024</p>', 3],
    ['<div>one <canvas>two</div><p>three <textarea>four</textarea></p>', 2],
  ] as [string, number][]) {
    const shown = await page.evaluate((source) => {
      const frame = document.createElement('iframe');
      document.body.append(frame);
      const inner = frame.contentDocument!;
      inner.body.innerHTML = source;
      const text = inner.body.innerText;
      frame.remove();
      return text.match(/[\p{L}\p{N}’]+/gu)?.length;
    }, html);
    expect(shown).toBe(words);
    await page.fill('#in-text', html);
    await expect(result).toContainText(new RegExp(`Words: ${words} .*read as HTML`), { timeout: 15000 });
  }
});

// 1 in 201 is 0.4975...%, and "aujourd'hui" is one entry of the French Wiktionary.
test('keyword-density: figures near a limit, and French', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-text', 'keyword' + ' filler'.repeat(200));
  await page.fill('#in-keyword', 'keyword');
  await page.fill('#in-min_count', '1');
  await expect(result).toContainText('Density: 0.498% (1 use in 201 words)', { timeout: 15000 });
  await expect(result).toContainText('0.498%  keyword');
  await expect(result).not.toContainText('Share of all words');
  await page.fill('#in-text', "Aujourd'hui, l'eau");
  await page.fill('#in-keyword', 'aujourd’hui');
  await page.selectOption('#in-language', 'french');
  await expect(result).toContainText('(1 use in 3 words)');
});

test('keyword-density: size limit', async ({ page }) => {
  await page.goto(url);
  await fillLarge(page, '#in-text', 'ab cd '.repeat(83_333) + 'ab');
  await expect(page.locator(out)).toContainText('Words: 166667', { timeout: 30000 });
  await fillLarge(page, '#in-text', 'ab cd '.repeat(83_333) + 'abc');
  await expect(page.locator(out)).toContainText('500001 characters; the limit is 500000', { timeout: 30000 });
});
