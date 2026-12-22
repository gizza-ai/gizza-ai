import { test, expect, fillLarge } from './fixtures';

const url = '/tools/excel-serial-date-converter/';
const out = '#tool-output';

// Microsoft Support, "Date systems in Excel": July 5, 2011 is 40729 (1900) and 39267 (1904).
test('excel-serial-date-converter: both directions, exact text', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-input', '40729');
  await expect(result).toContainText('2011-07-05', { timeout: 15000 });
  expect(await result.textContent()).toBe('2011-07-05\n\nWeekday: Tuesday\nDate system: Excel 1900');
  await page.fill('#in-input', 'July 5, 2011');
  await expect(result).toContainText('40729');
  expect(await result.textContent()).toBe(
    '40729\n\nRead as: 2011-07-05\nWeekday: Tuesday\nDate system: Excel 1900',
  );
  await page.selectOption('#in-date_system', 'excel-1904');
  await expect(result).toContainText('39267');
  // Google Sheets API reference: February 1st 1900 at 3pm is 33.625.
  await page.selectOption('#in-date_system', 'google-sheets');
  await page.fill('#in-input', '1900-02-01 3:00 PM');
  await expect(result).toContainText('33.625');
});

test('excel-serial-date-converter: deep link with every option', async ({ page }) => {
  await page.goto(`${url}?input=39267%0A03%2F04%2F2024&date_system=excel-1904&date_order=dmy`);
  await expect(page.locator(out)).toContainText('2011-07-05', { timeout: 15000 });
  expect(await page.locator(out).textContent()).toBe('39267 = 2011-07-05\n2024-04-03 = 43923');
});

test('excel-serial-date-converter: the example link on the page works', async ({ page }) => {
  await page.goto(url);
  const link = (await page.locator('.tool-cli-code').filter({ hasText: '?input=' }).textContent()) ?? '';
  await page.goto(link.trim().slice(link.trim().indexOf('/tools/')));
  await expect(page.locator(out)).toContainText('2024-01-01 12:00:00', { timeout: 15000 });
});

test('excel-serial-date-converter: example chips replace each other', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  const chip = (name: string) => page.getByRole('button', { name, exact: true }).click();
  await chip('Google Sheets: 33.625');
  await expect(result).toContainText('1900-02-01 15:00:00', { timeout: 15000 });
  await chip('Leap-year bug: 59, 60, 61');
  await expect(result).toContainText('59 = 1900-02-28');
  await expect(result).toContainText('60 = not a real date');
  await expect(result).toContainText('Excel shows 60 as 1900-02-29, a day that never existed');
  await expect(result).toContainText('61 = 1900-03-01');
  await chip('1904 system: 39267');
  await expect(result).toContainText('2011-07-05');
  await chip('2024-01-31 14:30');
  await expect(result).toContainText('45322.6041666667');
  await chip('45292.5');
  await expect(result).toContainText('2024-01-01 12:00:00');
});

test('excel-serial-date-converter: day and month order', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-input', '03/04/2024');
  await expect(result).toContainText('could be 2024-03-04 or 2024-04-03', { timeout: 15000 });
  await page.selectOption('#in-date_order', 'mdy');
  await expect(result).toContainText('Read as: 2024-03-04');
  await page.selectOption('#in-date_order', 'dmy');
  await expect(result).toContainText('Read as: 2024-04-03');
});

test('excel-serial-date-converter: errors say how to fix the input', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [input, message] of [
    ['45,292', 'without thousands separators'],
    ['-1', 'google-sheets'],
    ['2958466', '0 to 2958465'],
    ['20240131', 'enter 2024-01-31'],
    ['2023-02-29', 'February 2023 has only 28 days'],
    ['1899-12-31', 'before 1900-01-01'],
    ['1/2/24', 'four digits'],
    ['2024-01-01T10:00:00+02:00', 'UTC offset'],
    ['45292\nhello 😀', 'Value 2: "hello 😀"'],
  ]) {
    await page.fill('#in-input', input);
    await expect(result).toContainText(message, { timeout: 15000 });
  }
});

test('excel-serial-date-converter: size limit', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await fillLarge(page, '#in-input', '45292\n'.repeat(2000));
  await expect(result).toContainText('45292 = 2024-01-01', { timeout: 15000 });
  expect((await result.textContent())?.split('\n').length).toBe(2000);
  await fillLarge(page, '#in-input', '45292\n'.repeat(2001));
  await expect(result).toContainText('Convert at most 2000 at a time');
});
