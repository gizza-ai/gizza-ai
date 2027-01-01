import { readFile } from 'node:fs/promises';
import { test, expect, fillLarge } from './fixtures';

const url = '/tools/sitemap-generate/';
const file = '.smap-file';
const notes = '.smap-notes';
const deep = (params: Record<string, string>) => `${url}?${new URLSearchParams(params)}`;
const NS = 'http://www.sitemaps.org/schemas/sitemap/0.9';
const urlset = (...entries: string[]) => `<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="${NS}">\n${entries.map((e) => `  <url>\n${e}  </url>\n`).join('')}</urlset>\n`;
const loc = (address: string) => `    <loc>${address}</loc>\n`;

// The sample of Google's page "Build and submit a sitemap".
const GOOGLE = urlset(`${loc('https://www.example.com/foo.html')}    <lastmod>2022-06-04</lastmod>\n`);

test('sitemap-generate: every field, copy and download', async ({ page, context }) => {
  await context.grantPermissions(['clipboard-read', 'clipboard-write']);
  await page.goto(url);
  await page.fill('#in-url_list', 'https://www.example.com/foo.html');
  await page.fill('#in-lastmod', '2022-06-04');
  await expect.poll(() => page.locator(file).textContent()).toBe(GOOGLE);
  await expect(page.locator(notes)).toHaveCount(0);

  await page.getByRole('button', { name: 'Copy file' }).click();
  await expect.poll(() => page.evaluate(() => navigator.clipboard.readText())).toBe(GOOGLE);
  const [download] = await Promise.all([page.waitForEvent('download'), page.getByRole('link', { name: 'Download sitemap.xml' }).click()]);
  expect(download.suggestedFilename()).toBe('sitemap.xml');
  expect(await readFile(await download.path(), 'utf8')).toBe(GOOGLE);

  await page.selectOption('#in-changefreq', 'monthly');
  await page.fill('#in-priority', '.8');
  await page.fill('#in-sitemap_url', 'https://www.example.com/map.xml');
  await expect.poll(() => page.locator(file).textContent()).toBe(
    urlset(`${loc('https://www.example.com/foo.html')}    <lastmod>2022-06-04</lastmod>\n    <changefreq>monthly</changefreq>\n    <priority>0.8</priority>\n`),
  );
  await expect(page.getByRole('link', { name: 'Download map.xml' })).toBeVisible();
  await expect(page.locator(notes)).toContainText('Google ignores changefreq and priority');
});

test('sitemap-generate: the example on the page, by deep link', async ({ page }) => {
  await page.goto(deep({ url_list: 'https://example.com/ 2026-01-31 daily 1.0\nhttps://example.com/shop?cat=2&page=1 weekly\nhttps://example.com/über-uns' }));
  const example = await page.locator('.tool-content pre').nth(1).textContent();
  await expect.poll(() => page.locator(file).textContent()).toBe(example);
  await expect(page.locator(notes)).toContainText('percent-encoded');
});

test('sitemap-generate: split files and ZIP', async ({ page }) => {
  await page.goto(url);
  await page.getByRole('button', { name: 'Split with an index' }).click();
  // The form of the sample index in sitemaps.org/protocol.html.
  const index = `<?xml version="1.0" encoding="UTF-8"?>\n<sitemapindex xmlns="${NS}">\n${[1, 2, 3].map((n) => `  <sitemap>\n${loc(`https://example.com/sitemap-${n}.xml`)}  </sitemap>\n`).join('')}</sitemapindex>\n`;
  await expect.poll(() => page.locator(file).textContent()).toBe(index);
  const last = urlset(loc('https://example.com/d'));
  await page.locator('.smap-pick').selectOption({ index: 3 });
  await expect.poll(() => page.locator(file).textContent()).toBe(last);
  await expect(page.getByRole('link', { name: 'Download sitemap-3.xml' })).toBeVisible();

  const [download] = await Promise.all([page.waitForEvent('download'), page.getByRole('button', { name: 'Download all 4 files (ZIP)' }).click()]);
  expect(download.suggestedFilename()).toBe('sitemaps.zip');
  const zip = await readFile(await download.path());
  // From the end record (PKWARE APPNOTE 4.3.16) through the directory to each file.
  const end = zip.length - 22;
  expect(zip.readUInt32LE(end)).toBe(0x06054b50);
  const found: Record<string, string> = {};
  let at = zip.readUInt32LE(end + 16);
  for (let i = 0; i < zip.readUInt16LE(end + 10); i++) {
    const [size, nameLength, local] = [zip.readUInt32LE(at + 24), zip.readUInt16LE(at + 28), zip.readUInt32LE(at + 42)];
    const name = zip.toString('utf8', at + 46, at + 46 + nameLength);
    found[name] = zip.toString('utf8', local + 30 + nameLength, local + 30 + nameLength + size);
    at += 46 + nameLength;
  }
  expect(Object.keys(found)).toEqual(['sitemap.xml', 'sitemap-1.xml', 'sitemap-2.xml', 'sitemap-3.xml']);
  expect(found['sitemap.xml']).toBe(index);
  expect(found['sitemap-3.xml']).toBe(last);
});

test('sitemap-generate: wrong lines are explained', async ({ page }) => {
  await page.goto(deep({ url_list: 'https://example.com/\n/about\nhttp://example.com/a\nhttps://example.com/news,1' }));
  const out = page.locator('#tool-output');
  await expect(out).toContainText('line 2: /about is not a full address', { timeout: 15000 });
  await expect(out).toContainText('line 3: http://example.com/a is not on https://example.com');
  await expect(out).toContainText('line 4: https://example.com/news,1: it is not clear');
  await expect(out).toHaveClass(/error/);
  await page.fill('#in-url_list', 'https://example.com/<img src=x onerror=alert(1)>');
  await expect(out).toContainText('remove the <');
  await expect(out.locator('img')).toHaveCount(0);
  await page.fill('#in-url_list', 'https://example.com/a');
  await page.fill('#in-lastmod', '01/02/2026');
  await expect(out).toContainText('lastmod: 01/02/2026 is not a date in the form year-month-day');
  await page.fill('#in-lastmod', '');
  await expect.poll(() => page.locator(file).textContent()).toBe(urlset(loc('https://example.com/a')));
  await expect(out).not.toHaveClass(/error/);
});

test('sitemap-generate: examples and reset', async ({ page }) => {
  await page.goto(url);
  for (const [label, count, text] of [
    ['Plain list', 3, '<loc>https://example.com/contact</loc>'],
    ['Dates per page', 3, '<lastmod>2026-01-30T09:15:00+01:00</lastmod>'],
    ['CSV with a header', 3, '<loc>https://example.com/shop?cat=2&amp;page=1</loc>\n    <lastmod>2026-01-15</lastmod>\n    <changefreq>weekly</changefreq>\n    <priority>0.8</priority>'],
  ] as const) {
    await page.getByRole('button', { name: label }).click();
    await expect.poll(async () => (await page.locator(file).textContent())?.includes(text)).toBe(true);
    await expect(page.locator('.smap-summary')).toContainText(`${count} addresses`);
  }
  await page.locator('#tool-reset').click();
  await expect(page.locator('#in-url_list')).toHaveValue('');
  await expect(page.locator('#in-changefreq')).toHaveValue('none');
  await expect(page.locator('#in-max_urls')).toHaveValue('50000');
  await expect(page.locator(file)).toHaveCount(0);
});

test('sitemap-generate: the limit of 100,000 addresses', async ({ page }) => {
  await page.goto(url);
  const list = Array.from({ length: 100_000 }, (_, i) => `https://example.com/${i}`);
  await fillLarge(page, '#in-url_list', list.join('\n'));
  await expect(page.locator('.smap-pick option')).toHaveText([/index of 2 sitemaps/, /sitemap-1\.xml: 50,000 addresses/, /sitemap-2\.xml: 50,000 addresses/]);
  await expect(page.locator('.smap-status')).toContainText('100,000 lines loaded and used');
  await page.locator('.smap-pick').selectOption({ index: 2 });
  await expect(page.locator('.smap-cut')).toBeVisible();
  const [download] = await Promise.all([page.waitForEvent('download'), page.getByRole('link', { name: 'Download sitemap-2.xml' }).click()]);
  expect(await readFile(await download.path(), 'utf8')).toBe(urlset(...list.slice(50_000).map(loc)));
  await fillLarge(page, '#in-url_list', [...list, 'https://example.com/last'].join('\n'));
  await expect(page.locator('#tool-output')).toContainText('at most 100000 addresses');
  await page.getByRole('button', { name: 'Remove list' }).click();
  await page.fill('#in-url_list', 'https://example.com/a');
  await expect.poll(() => page.locator(file).textContent()).toBe(urlset(loc('https://example.com/a')));
});

test('sitemap-generate: a long list from a file and from the clipboard', async ({ page, context }) => {
  await context.grantPermissions(['clipboard-read', 'clipboard-write']);
  await page.goto(url);
  const list = Array.from({ length: 4000 }, (_, i) => `https://example.com/${i}`);
  const open = (name: string, buffer: Buffer) => page.setInputFiles('#smap-chooser', { name, mimeType: 'text/csv', buffer });
  await open('list.csv', Buffer.from(['url,priority', ...list.map((u) => `${u},0.5`)].join('\r\n')));
  await expect(page.locator('.smap-summary')).toContainText('sitemap.xml: 4,000 addresses');
  await expect(page.locator('.smap-status')).toContainText('4,001 lines');
  await page.locator('#tool-reset').click();
  await expect(page.locator('#in-url_list')).toHaveValue('');
  await expect(page.locator('#in-url_list')).toBeEditable();

  // "Unicode text" of Excel, then a file in Windows-1252.
  await open('list.txt', Buffer.from('\ufeffhttps://example.com/\u00fc\t2026-01-31\r\n', 'utf16le'));
  await expect.poll(() => page.locator(file).textContent()).toBe(urlset(`${loc('https://example.com/%C3%BC')}    <lastmod>2026-01-31</lastmod>\n`));
  await open('old.csv', Buffer.from('https://example.com/\u00fc', 'latin1'));
  await expect(page.locator('.smap-status')).toContainText('old.csv is not UTF-8 text');

  await page.fill('#in-url_list', 'https://example.com/first\n');
  await page.evaluate((text) => navigator.clipboard.writeText(text), list.join('\n'));
  await page.locator('#in-url_list').press('Control+End');
  await page.locator('#in-url_list').press('Control+V');
  await expect(page.locator('.smap-summary')).toContainText('4,001 addresses');
});
