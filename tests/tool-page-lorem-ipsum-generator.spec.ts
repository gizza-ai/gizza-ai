import { test, expect } from './fixtures';

const URL = '/tools/lorem-ipsum-generator/';
// The standard passage as on lipsum.com.
const PASSAGE =
  'Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation ullamco laboris nisi ut aliquip ex ea commodo consequat. Duis aute irure dolor in reprehenderit in voluptate velit esse cillum dolore eu fugiat nulla pariatur. Excepteur sint occaecat cupidatat non proident, sunt in culpa qui officia deserunt mollit anim id est laborum.';

test('lorem-ipsum-generator: default text, passage and counts', async ({ page }) => {
  await page.goto(URL);
  const out = page.locator('#tool-output');
  const counts = page.locator('#lorem-counts');
  await expect(counts).toContainText('3 paragraphs, ', { timeout: 15000 });
  const text = (await out.textContent()) ?? '';
  expect(text.startsWith(PASSAGE + '\n\n')).toBe(true);
  expect(text.split('\n\n')).toHaveLength(3);
  const words = text.split(/\s+/).length;
  const letters = text.replace(/\s/g, '').length;
  await expect(counts).toContainText(`${words} words, ${text.length} characters (${letters} without spaces)`);

  await page.getByRole('button', { name: 'The standard passage' }).click();
  await expect(out).toHaveText(PASSAGE);
  await expect(counts).toHaveText('1 paragraph, 4 sentences, 69 words, 445 characters (377 without spaces)');
  await expect(page.locator('#lorem-notes')).toContainText('the same for every seed');
});

test('lorem-ipsum-generator: a link with a seed gives the text of the command line', async ({ page }) => {
  await page.goto(`${URL}?count=12&unit=words&start=random&seed=42`);
  const out = page.locator('#tool-output');
  // The same text is in the core tests (same_seed_same_text).
  const expected = 'Culpa lorem eu blanditiis quas explicabo nostrum odit maxime soluta tempor adipisci.';
  await expect(out).toHaveText(expected, { timeout: 15000 });

  await page.click('#lorem-new');
  await expect(out).not.toHaveText(expected);
  expect(await page.inputValue('#in-seed')).toMatch(/^\d+$/);
  await page.fill('#in-seed', '42');
  await expect(out).toHaveText(expected);
});

test('lorem-ipsum-generator: HTML, Markdown and exact characters', async ({ page }) => {
  await page.goto(URL);
  const out = page.locator('#tool-output');
  await page.fill('#in-count', '160');
  await page.selectOption('#in-unit', 'characters');
  await page.selectOption('#in-start', 'opening');
  const counts = page.locator('#lorem-counts');
  await expect(counts).toContainText('160 characters', { timeout: 15000 });
  const plain = (await out.textContent()) ?? '';
  expect(plain).toHaveLength(160);
  expect(plain).toMatch(/^Lorem ipsum dolor sit amet, consectetur adipiscing elit\. .*[a-z]\.$/);
  await page.selectOption('#in-format', 'html');
  await expect(out).toHaveText(`<p>${plain}</p>`);
  await expect(counts).toContainText('160 characters');
  await expect(page.locator('#lorem-notes')).toContainText('without the <p> tags');
  await page.selectOption('#in-format', 'markdown');
  await expect(out).toHaveText(plain);
});

test('lorem-ipsum-generator: limits and wrong input', async ({ page }) => {
  await page.goto(`${URL}?count=10000&unit=words`);
  const out = page.locator('#tool-output');
  const counts = page.locator('#lorem-counts');
  await expect(counts).toContainText(' 10000 words, ', { timeout: 15000 });
  await page.fill('#in-count', '10001');
  await expect(out).toContainText('the limit is 10000 words per request');
  await expect(counts).toBeHidden();
  await page.fill('#in-count', '0');
  await expect(out).toContainText('Use a whole number from 1 to 10000 for words.');
  await page.fill('#in-count', '2.5');
  await expect(out).toContainText('digits only');
  await page.fill('#in-count', '');
  await expect(out).toContainText('Enter a count');
  await page.fill('#in-count', '1');
  await expect(out).toHaveText('Lorem.');
});
