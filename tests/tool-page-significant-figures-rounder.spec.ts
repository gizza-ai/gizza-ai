import { test, expect, fillLarge } from './fixtures';

const url = '/tools/significant-figures-rounder/';
const out = '#tool-output';

// NIST SP 811, B.7.1: 6.9749505 to 7 digits is 6.974950 (half to even), 6.9749515 to 5 is 6.9750.
test('significant-figures-rounder: exact text and every option', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-input', '6.9749515');
  await page.fill('#in-figures', '5');
  await expect(result).toContainText('6.9750', { timeout: 15000 });
  expect(await result.textContent()).toBe('6.9750\n\nScientific: 6.9750 × 10^0');
  await page.fill('#in-input', '6.9749505');
  await page.fill('#in-figures', '7');
  await expect(result).toContainText('6.974951');
  await page.selectOption('#in-rounding', 'half-even');
  await expect(result).toContainText(/^6\.974950/);
  await expect(result).toContainText('half-up rounding gives 6.974951 instead');
  await page.selectOption('#in-notation', 'scientific');
  await expect(result).toContainText(/^6\.974950 × 10\^0/);
  await page.selectOption('#in-notation', 'e-notation');
  await expect(result).toContainText(/^6\.974950e0/);
});

test('significant-figures-rounder: deep link with every option', async ({ page }) => {
  await page.goto(`${url}?input=2%2C5%0A1.234%2C56&figures=1&rounding=half-even&notation=e-notation&comma=decimal`);
  await expect(page.locator(out)).toContainText('1e3', { timeout: 15000 });
  expect((await page.locator(out).textContent())?.split('\n').slice(0, 2)).toEqual(['2,5\t2e0', '1.234,56\t1e3']);
});

test('significant-figures-rounder: the example link on the page works', async ({ page }) => {
  await page.goto(url);
  const link = (await page.locator('.tool-cli-code').filter({ hasText: '?input=' }).textContent()) ?? '';
  await page.goto(link.trim().slice(link.trim().indexOf('/tools/')));
  await expect(page.locator(out)).toContainText('0.00457', { timeout: 15000 });
});

test('significant-figures-rounder: example chips replace each other', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  const chip = (name: string) => page.getByRole('button', { name, exact: true }).click();
  await chip('Half to even: 2.5');
  await expect(result).toContainText(/^2\s/, { timeout: 15000 });
  await chip('Scientific: 299792458');
  await expect(result).toContainText(/^2\.998 × 10\^8/);
  await chip('A list to 2');
  await expect(result).toContainText('0.050');
  expect(await result.textContent()).toBe('1234.5\t1200\n0.04999\t0.050\n-87.65\t-88');
  await chip('9.996 to 3');
  await expect(result).toContainText(/^10\.0/);
  await chip('0.0045678 to 3');
  await expect(result).toContainText(/^0\.00457/);
});

test('significant-figures-rounder: a comma can be thousands, decimal or separator', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-input', '1,500');
  await expect(result).toContainText('could mean 1500', { timeout: 15000 });
  await page.selectOption('#in-comma', 'thousands');
  await expect(result).toContainText('Scientific: 1.50 × 10^3');
  await page.selectOption('#in-comma', 'decimal');
  await expect(result).toContainText('Scientific: 1.50 × 10^0');
  await page.selectOption('#in-comma', 'separator');
  await expect(result).toContainText('1\t1.00', { useInnerText: false });
  await expect(result).toContainText('500\t500');
});

test('significant-figures-rounder: notes and errors', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [input, message] of [
    ['1000.4', 'Write 1.00 × 10^3'],
    ['5', 'only 1 significant figure'],
    ['0.00', 'Zero has no significant figures'],
    ['1,234,567', 'read as thousands separators'],
    ['1 500', 'one number with a space'],
    ['5 kg', 'Leave out units'],
    ['12\nhello 😀', 'Value 2: "hello"'],
    ['1e301', '1e-300'],
  ]) {
    await page.fill('#in-input', input);
    await expect(result).toContainText(message, { timeout: 15000 });
  }
  await page.fill('#in-input', '12.5');
  for (const figures of ['101', '0', '2.5', '']) {
    await page.fill('#in-figures', figures);
    await expect(result).toContainText('whole number from 1 to 100');
    await page.fill('#in-figures', '3');
    await expect(result).toContainText(/^12\.5/);
  }
});

test('significant-figures-rounder: size limit', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-figures', '2');
  await fillLarge(page, '#in-input', '1.26\n'.repeat(2000));
  await expect(result).toContainText('1.3', { timeout: 15000 });
  expect((await result.textContent())?.split('\n').length).toBe(2000);
  await fillLarge(page, '#in-input', '1.26\n'.repeat(2001));
  await expect(result).toContainText('more than 2000 numbers');
});
