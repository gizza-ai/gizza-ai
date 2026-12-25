import { test, expect, fillLarge } from './fixtures';

const url = '/tools/mime-type-lookup/';
const out = '#tool-output';

// Expected types: MDN, "Common media types", and the IANA media types registry.
test('mime-type-lookup: extension, file name and content type', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-query', 'Report.PDF');
  await expect(result).toContainText('.pdf → application/pdf', { timeout: 15000 });
  expect(await result.textContent()).toBe('.pdf → application/pdf\n\n- Format: PDF document\n- IANA registry: registered');
  await page.fill('#in-query', 'image/jpeg');
  await expect(result).toContainText('image/jpeg → .jpg');
  await expect(result).toContainText('All extensions: .jpg, .jpeg, .jpe');
  await page.fill('#in-query', 'application/font-woff');
  await expect(result).toContainText('The registered name is font/woff.');
  await page.fill('#in-query', '');
  await expect(result).toHaveText('');
});

test('mime-type-lookup: deep link with a list', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams({ query: 'woff2, フォト.png, image/svg+xml' })}`);
  const result = page.locator(out);
  await expect(result).toContainText('font/woff2', { timeout: 15000 });
  expect(await result.textContent()).toBe('woff2 → font/woff2\nフォト.png → image/png\nimage/svg+xml → .svg');
});

test('mime-type-lookup: the other meaning is named', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-query', '.ts');
  await expect(result).toContainText('.ts → video/mp2t', { timeout: 15000 });
  await expect(result).toContainText('Also used for .ts: text/typescript (TypeScript source)');
  await page.fill('#in-query', 'Smith, John.pdf');
  await expect(result).toContainText('.pdf → application/pdf');
  await expect(result).toContainText('Read as one file name');
});

test('mime-type-lookup: errors and limits', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-query', 'jpge');
  await expect(result).toContainText('Did you mean .jpeg', { timeout: 15000 });
  // Nothing found is an error; one known entry is enough for a result.
  const unknown = Array.from({ length: 99 }, (_, i) => `zq${i}vw`).join(',');
  await fillLarge(page, '#in-query', unknown);
  await expect(result).toContainText('And 94 more entries were not found.');
  await fillLarge(page, '#in-query', `${unknown},png`);
  await expect(result).toContainText('png → image/png');
  await expect(result).toContainText('zq98vw → not found');
  await fillLarge(page, '#in-query', Array(100).fill('a.gif').join('\n'));
  await expect(result).toContainText('image/gif');
  await fillLarge(page, '#in-query', Array(101).fill('a.gif').join('\n'));
  await expect(result).toContainText('The input has 101 entries. The limit is 100.');
  await fillLarge(page, '#in-query', 'x'.repeat(10001));
  await expect(result).toContainText('The limit is 10000.');
});

test('mime-type-lookup: every example works', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [label, text] of [
    ['.docx', '.docx → application/vnd.openxmlformats-officedocument.wordprocessingml.document'],
    ['image/jpeg', 'image/jpeg → .jpg'],
    ['Web fonts and images', 'image/vnd.microsoft.icon'],
    ['All audio types', 'audio/mpeg'],
  ]) {
    await page.getByRole('button', { name: label, exact: true }).click();
    await expect(result).toContainText(text, { timeout: 15000 });
  }
});
