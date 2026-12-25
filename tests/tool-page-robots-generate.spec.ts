import { readFile } from 'node:fs/promises';
import { test, expect, fillLarge } from './fixtures';

const url = '/tools/robots-generate/';
const file = '.rob-file';
const notes = '.rob-notes';
const deep = (params: Record<string, string>) => `${url}?${new URLSearchParams(params)}`;

// The first example of Google's guide "Create and submit a robots.txt file".
const GOOGLE = 'User-agent: Googlebot\nDisallow: /nogooglebot/\n\nUser-agent: *\nAllow: /\n\nSitemap: https://www.example.com/sitemap.xml\n';

test('robots-generate: every field, copy and download', async ({ page, context }) => {
  await context.grantPermissions(['clipboard-read', 'clipboard-write']);
  await page.goto(url);
  await page.fill('#in-disallow', '/nogooglebot/');
  await page.fill('#in-user_agent', 'Googlebot');
  await page.fill('#in-groups', 'User-agent: *\nAllow: /');
  await page.fill('#in-sitemaps', 'https://www.example.com/sitemap.xml');
  await expect.poll(() => page.locator(file).textContent()).toBe(GOOGLE);
  await expect(page.locator(notes)).toHaveCount(0);

  await page.getByRole('button', { name: 'Copy file' }).click();
  await expect.poll(() => page.evaluate(() => navigator.clipboard.readText())).toBe(GOOGLE);
  const [download] = await Promise.all([page.waitForEvent('download'), page.getByRole('link', { name: 'Download robots.txt' }).click()]);
  expect(download.suggestedFilename()).toBe('robots.txt');
  expect(await readFile(await download.path(), 'utf8')).toBe(GOOGLE);

  await page.fill('#in-allow', '/nogooglebot/help/');
  await page.fill('#in-crawl_delay', '10');
  await page.fill('#in-block_crawlers', 'GPTBot, CCBot');
  await expect.poll(() => page.locator(file).textContent()).toBe(
    'User-agent: Googlebot\nAllow: /nogooglebot/help/\nDisallow: /nogooglebot/\nCrawl-delay: 10\n\nUser-agent: *\nAllow: /\n\nUser-agent: GPTBot\nUser-agent: CCBot\nDisallow: /\n\nSitemap: https://www.example.com/sitemap.xml\n',
  );
  await expect(page.locator(notes)).toContainText('Google ignores it');
});

test('robots-generate: deep link, encoding and notes', async ({ page }) => {
  await page.goto(deep({ disallow: 'über uns/\n/tmp', groups: 'User-agent: Googlebot\nDisallow: /tmp' }));
  // Python: urllib.parse.quote("/über uns/")
  await expect.poll(() => page.locator(file).textContent()).toBe('User-agent: *\nDisallow: /%C3%BCber%20uns/\nDisallow: /tmp\n\nUser-agent: Googlebot\nDisallow: /tmp\n');
  await expect(page.locator(notes)).toContainText('Not blocked for Googlebot: /%C3%BCber%20uns/.');
  await expect(page.locator(notes)).toContainText('/tmp also blocks /tmp.html');
  await expect(page.locator(notes)).toContainText('a slash was added');
});

test('robots-generate: unclear input is explained', async ({ page }) => {
  await page.goto(deep({ disallow: '/a,/b' }));
  const out = page.locator('#tool-output');
  await expect(out).toContainText('several paths or one path with a comma', { timeout: 15000 });
  await expect(out).toHaveClass(/error/);
  await page.fill('#in-disallow', '/a/');
  await expect.poll(() => page.locator(file).textContent()).toBe('User-agent: *\nDisallow: /a/\n');
  await expect(out).not.toHaveClass(/error/);
  await page.fill('#in-user_agent', 'Google');
  await expect(out).toContainText('Use Googlebot');
  await page.fill('#in-user_agent', '*');
  await page.fill('#in-sitemaps', '/sitemap.xml');
  await expect(out).toContainText('such as https://example.com/sitemap.xml');
  await page.fill('#in-sitemaps', '');
  await page.fill('#in-disallow', '/<img src=x onerror=alert(1)>');
  await expect(out).toContainText('use * for a part that varies');
  await expect(out.locator('img')).toHaveCount(0);
});

test('robots-generate: examples and reset', async ({ page }) => {
  await page.goto(url);
  for (const [label, text] of [
    ['Block a folder, add a sitemap', 'User-agent: *\nDisallow: /admin/\n\nSitemap: https://example.com/sitemap.xml\n'],
    ['WordPress', 'User-agent: *\nAllow: /wp-admin/admin-ajax.php\nDisallow: /wp-admin/\n\nSitemap: https://example.com/wp-sitemap.xml\n'],
    ['Online shop', 'User-agent: *\nDisallow: /cart/\nDisallow: /checkout/\nDisallow: /account/\nDisallow: /*?sort=\nDisallow: /*&sort=\n\nSitemap: https://example.com/sitemap.xml\n'],
    ['Keep AI training bots out', 'User-agent: GPTBot\nUser-agent: ClaudeBot\nUser-agent: CCBot\nUser-agent: Google-Extended\nUser-agent: Applebot-Extended\nUser-agent: Bytespider\nUser-agent: meta-externalagent\nDisallow: /\n'],
    ['Only Googlebot and bingbot', 'User-agent: *\nDisallow: /\n\nUser-agent: Googlebot\nUser-agent: bingbot\nAllow: /\n'],
    ['Block everything (test site)', 'User-agent: *\nDisallow: /\n'],
  ]) {
    await page.getByRole('button', { name: label }).click();
    await expect.poll(() => page.locator(file).textContent()).toBe(text);
  }
  await page.locator('#tool-reset').click();
  await expect(page.locator('#in-disallow')).toHaveValue('');
  await expect(page.locator('#in-user_agent')).toHaveValue('*');
  await expect.poll(() => page.locator(file).textContent()).toBe('User-agent: *\nDisallow:\n');
});

test('robots-generate: the limit of 1000 paths', async ({ page }) => {
  await page.goto(url);
  const paths = Array.from({ length: 1000 }, (_, i) => `/${i}/`);
  await fillLarge(page, '#in-disallow', paths.join('\n'));
  await expect.poll(() => page.locator(file).textContent()).toBe(`User-agent: *\n${paths.map((p) => `Disallow: ${p}\n`).join('')}`);
  await fillLarge(page, '#in-disallow', [...paths, '/last/'].join('\n'));
  await expect(page.locator('#tool-output')).toContainText('at most 1000');
});
