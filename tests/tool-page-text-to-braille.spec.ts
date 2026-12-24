import { test, expect, fillLarge } from './fixtures';

const url = '/tools/text-to-braille/';
const out = '#tool-output';
const details = '.braille-details';

// Expected cells: examples in The Rules of Unified English Braille, third edition 2024
// (iceb.org), and liblouis 3.33.0 with the table en-ueb-g1.ctb.
test('text-to-braille: letters, capitals, numbers and accents', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [text, braille] of [
    ['Hello World 123', '⠠⠓⠑⠇⠇⠕ ⠠⠺⠕⠗⠇⠙ ⠼⠁⠃⠉'],
    ['ABCs', '⠠⠠⠁⠃⠉⠠⠄⠎'],
    ['STOP THE CAR, he said', '⠠⠠⠠⠎⠞⠕⠏ ⠞⠓⠑ ⠉⠁⠗⠂⠠⠄ ⠓⠑ ⠎⠁⠊⠙'],
    ['crème brûlée', '⠉⠗⠘⠡⠑⠍⠑ ⠃⠗⠘⠩⠥⠇⠘⠌⠑⠑'],
    ['$23,783,200', '⠈⠎⠼⠃⠉⠂⠛⠓⠉⠂⠃⠚⠚'],
    ['3b', '⠼⠉⠰⠃'],
  ]) {
    await page.fill('#in-text', text);
    await expect(result).toHaveText(braille, { timeout: 15000 });
  }
  await expect(page.locator(details)).toContainText('⠰ the next sign is a letter');
  await page.fill('#in-text', '');
  await expect(result).toHaveText('');
  await expect(page.locator(details)).toBeHidden();
});

test('text-to-braille: formats, capitals off and line width', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-text', 'The quick brown fox jumps');
  await page.selectOption('#in-format', 'brf');
  await expect(result).toHaveText(',THE QUICK BROWN FOX JUMPS', { timeout: 15000 });
  await page.fill('#in-cells_per_line', '20');
  await expect.poll(() => result.textContent()).toBe(',THE QUICK BROWN FOX\nJUMPS');
  await page.uncheck('#in-capitals');
  await expect.poll(() => result.textContent()).toBe('THE QUICK BROWN FOX\nJUMPS');
  await page.fill('#in-text', 'Hi 5');
  await page.selectOption('#in-format', 'dots');
  await expect(result).toHaveText('125-24 3456-15');
  await page.fill('#in-cells_per_line', '10');
  await expect(result).toContainText('Use 20 to 100, or 0');
  await expect(page.locator(details)).toBeHidden();
});

test('text-to-braille: deep link with a note', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams({ text: '7-5=2\n4 500 000 😀', format: 'unicode' })}`);
  const result = page.locator(out);
  await expect(result).toContainText('⠼⠛⠤⠼⠑⠐⠶⠼⠃', { timeout: 15000 });
  expect(await result.textContent()).toBe('⠼⠛⠤⠼⠑⠐⠶⠼⠃\n⠼⠙ ⠼⠑⠚⠚ ⠼⠚⠚⠚ ⠹');
  const notes = page.locator(`${details} li`);
  await expect(notes.filter({ hasText: 'For a minus sign' })).toHaveCount(1);
  await expect(notes.filter({ hasText: 'separate numbers' })).toHaveCount(1);
  await expect(notes.filter({ hasText: 'no braille sign for 😀' })).toHaveCount(1);
});

test('text-to-braille: errors and limits', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-text', 'ok\n日本');
  await expect(result).toContainText('No braille sign for 日 (U+65E5), 本 (U+672C), first on line 2', { timeout: 15000 });
  await page.fill('#in-text', '⠓⠊');
  await expect(result).toContainText('already has braille');
  await fillLarge(page, '#in-text', 'a'.repeat(20000));
  await expect.poll(async () => (await result.textContent())?.length).toBe(20000);
  await fillLarge(page, '#in-text', 'a'.repeat(20001));
  await expect(result).toContainText('The limit is 20000');
});

test('text-to-braille: every example works', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [label, text] of [
    ['Hello World 123', '⠠⠓⠑⠇⠇⠕ ⠠⠺⠕⠗⠇⠙ ⠼⠁⠃⠉'],
    ['Sign in capitals', '⠠⠠⠠⠺⠁⠗⠝⠊⠝⠛⠒ ⠙⠕ ⠝⠕⠞ ⠑⠝⠞⠑⠗⠠⠄'],
    ['Quotation and price', '⠦⠠⠞⠓⠑ ⠉⠁⠋⠘⠌⠑ ⠉⠕⠎⠞⠎ ⠈⠎⠼⠙⠲⠑⠚⠂⠴ ⠎⠓⠑ ⠎⠁⠊⠙⠲'],
    ['Embosser file, 40 cells', ',THE QUICK BROWN FOX JUMPS OVER THE LAZY DOG4 ,IT IS #C3#DE PM4'],
    ['Dot numbers', '6-12-1235-1-24-123-123-15'],
  ]) {
    await page.getByRole('button', { name: label, exact: true }).click();
    await expect(result).toHaveText(text, { timeout: 15000 });
  }
});
