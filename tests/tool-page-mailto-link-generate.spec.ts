import { test, expect, fillLarge } from './fixtures';
import type { Page } from '@playwright/test';

const url = '/tools/mailto-link-generate/';
const out = '#tool-output';
const deep = (params: Record<string, string>) => `${url}?${new URLSearchParams(params)}`;
const version = (page: Page, name: string) => page.getByLabel(name, { exact: true });

// The link and the form of the anchor are from RFC 6068, section 6.1.
test('mailto-link-generate: RFC 6068 example', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-to', 'joe@an.example');
  await page.fill('#in-cc', 'bob@an.example');
  await page.fill('#in-body', 'hello');
  await page.fill('#in-link_text', 'Greet');
  await expect(version(page, 'Mailto link')).toHaveValue('mailto:joe@an.example?cc=bob@an.example&body=hello');
  await expect(version(page, 'HTML')).toHaveValue('<a href="mailto:joe@an.example?cc=bob@an.example&amp;body=hello">Greet</a>');
  await expect(version(page, 'Markdown')).toHaveValue('[Greet](mailto:joe@an.example?cc=bob@an.example&body=hello)');
  await expect(page.getByRole('link', { name: 'Open in email app' })).toHaveAttribute('href', 'mailto:joe@an.example?cc=bob@an.example&body=hello');
  await expect(page.locator(out)).toContainText('(50 characters)');
  // Two lines in the body, from the same section.
  await page.goto(url);
  await page.fill('#in-to', 'infobot@example.com');
  await page.fill('#in-body', 'send current-issue\nsend index');
  await expect(version(page, 'Mailto link')).toHaveValue('mailto:infobot@example.com?body=send%20current-issue%0D%0Asend%20index');
});

test('mailto-link-generate: the browser reads the HTML back as typed', async ({ page, context }) => {
  await context.grantPermissions(['clipboard-read', 'clipboard-write']);
  const subject = `50% off? A&B = #1 + "tea" 'x' (y) 日本 🎉`;
  const text = '<img src=x onerror=alert(1)> & "us"';
  await page.goto(deep({ to: 'a+b@x.org', subject, body: 'one\ntwo', link_text: text }));
  await expect(version(page, 'HTML')).toHaveValue(/^<a href="mailto:/);
  await page.getByRole('button', { name: 'Copy HTML' }).click();
  const read = await page.evaluate(async () => {
    const doc = new DOMParser().parseFromString(await navigator.clipboard.readText(), 'text/html');
    const a = doc.querySelector('a')!;
    const link = new URL(a.href);
    const fields = link.search.slice(1).split('&').map((f) => f.split('=').map(decodeURIComponent));
    return { to: link.pathname, fields, text: a.textContent, elements: doc.body.querySelectorAll('*').length };
  });
  expect(read).toEqual({ to: 'a+b@x.org', fields: [['subject', subject], ['body', 'one\r\ntwo']], text, elements: 1 });
  await expect(page.locator(`${out} img`)).toHaveCount(0);
  await page.getByRole('button', { name: 'Copy Mailto link' }).click();
  await expect.poll(() => page.evaluate(() => navigator.clipboard.readText())).toBe(await version(page, 'Mailto link').inputValue());
});

test('mailto-link-generate: pasted lists and line breaks', async ({ page }) => {
  await page.goto(url);
  const paste = (field: string, text: string) =>
    page.locator(`#in-${field}`).evaluate((el, value) => {
      const data = new DataTransfer();
      data.setData('text/plain', value);
      el.dispatchEvent(new ClipboardEvent('paste', { clipboardData: data, bubbles: true, cancelable: true }));
    }, text);
  await paste('to', 'a@example.com\r\nb@example.com,\nc@example.com\n');
  await expect(page.locator('#in-to')).toHaveValue('a@example.com, b@example.com, c@example.com');
  await paste('subject', 'Hello\nworld');
  await expect(version(page, 'Mailto link')).toHaveValue('mailto:a@example.com,b@example.com,c@example.com?subject=Hello%20world');
  await page.goto(deep({ to: 'a@example.com\nb@example.com', subject: 'Hello\nworld' }));
  await expect(version(page, 'Mailto link')).toHaveValue('mailto:a@example.com,b@example.com?subject=Hello%20world');
});

test('mailto-link-generate: errors, notes and recovery', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [field, value, message] of [
    ['to', 'Doe, Jane <jane@example.com>', 'put the name in double quotes'],
    ['cc', 'a@example.com b@example.com', 'comma between two addresses'],
    ['bcc', 'jane@example.com.', 'remove the dot at the end'],
  ]) {
    await page.fill(`#in-${field}`, value);
    await expect(result).toContainText(message);
    await expect(result).toHaveClass(/error/);
    await page.fill(`#in-${field}`, '');
    await expect(result).toHaveText('');
  }
  await page.fill('#in-bcc', '"Doe, Jane" <jane@example.com>');
  await expect(result).not.toHaveClass(/error/);
  await expect(version(page, 'Mailto link')).toHaveValue('mailto:?bcc=jane@example.com');
  await expect(page.locator('.mailto-notes li')).toHaveCount(2);
  await expect(page.locator('.mailto-notes')).toContainText('names are left out');
  await page.fill('#in-bcc', '');
  // "mailto:?body=" has 13 characters.
  await fillLarge(page, '#in-body', 'x'.repeat(1987));
  await expect(result).toContainText('(2000 characters)');
  await expect(page.locator('.mailto-notes')).toHaveCount(0);
  await fillLarge(page, '#in-body', 'x'.repeat(1988));
  await expect(page.locator('.mailto-notes')).toContainText('The link has 2001 characters');
  await fillLarge(page, '#in-body', 'x'.repeat(31988));
  await expect(result).toContainText('at most 32000 are allowed');
});

test('mailto-link-generate: examples on the page', async ({ page }) => {
  await page.goto(url);
  for (const [label, link] of [
    ['Contact link', 'mailto:hello@example.com?subject=Question%20about%20my%20order&body=Hello%2C%0D%0A%0D%0Amy%20order%20number%20is%3A%20'],
    ['Share a page', 'mailto:?subject=Worth%20reading&body=I%20thought%20you%20might%20like%20this%3A%0D%0Ahttps%3A%2F%2Fexample.com%2Farticle%3Fid%3D7%26lang%3Den'],
    ['Two recipients and cc', 'mailto:jane@example.com,bob@example.com?cc=team%2Bsales@example.com&subject=Q%26A%3A%2050%25%20off%3F'],
  ]) {
    await page.getByRole('button', { name: label }).click();
    await expect(version(page, 'Mailto link')).toHaveValue(link);
  }
  // The worked example in the text is this last one.
  const printed = (await page.locator('pre').allTextContents()).join('\n');
  expect(printed).toContain(await version(page, 'Mailto link').inputValue());
  expect(printed).toContain(await version(page, 'HTML').inputValue());
  await page.click('#tool-reset');
  await expect(page.locator(out)).toHaveText('');
  // The example address that the page prints works too.
  const example = printed.match(/\/tools\/mailto-link-generate\/\?\S+/)![0];
  await page.goto(example);
  await expect(version(page, 'Mailto link')).toHaveValue(/^mailto:jane@example\.com,bob@example\.com\?cc=/);
});
