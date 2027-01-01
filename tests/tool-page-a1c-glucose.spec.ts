import { test, expect } from './fixtures';

const url = '/tools/a1c-glucose/';
const out = '#tool-output';

// Nathan et al., Diabetes Care 2008, table 2: 7% is 154 (123-185) mg/dL and 8.6 (6.8-10.3) mmol/L.
// NGSP table: 7% is 53 mmol/mol.
test('a1c-glucose: exact result', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await expect(result).toHaveText('');
  await page.fill('#in-value', '7%');
  await expect(result).toContainText('154 mg/dL', { timeout: 15000 });
  expect(await result.textContent()).toBe(
    [
      'An A1C of 7% (53 mmol/mol) means an estimated average glucose of 154 mg/dL (8.6 mmol/L).',
      '',
      'A1C in % (NGSP)              7%',
      'A1C in mmol/mol (IFCC)       53 mmol/mol',
      'Estimated average glucose    154 mg/dL = 8.6 mmol/L',
      '95% of people with this A1C  123 to 185 mg/dL = 6.8 to 10.3 mmol/L',
      '',
      'This is an estimated average over about 3 months. It is not a fasting value or a single reading, and not a diagnosis.',
      '',
      'Equation: ADAG study (Nathan et al., Diabetes Care 2008).',
    ].join('\n'),
  );
});

// The same table: 212 mg/dL and 11.8 mmol/L are 9%, which is 75 mmol/mol (NGSP).
test('a1c-glucose: deep link', async ({ page }) => {
  for (const value of ['212 mg/dL', '11.8 mmol/L']) {
    await page.goto(`${url}?${new URLSearchParams({ value })}`);
    const result = page.locator(out);
    await expect(page.locator('#in-value')).toHaveValue(value);
    await expect(result).toContainText('means an estimated A1C of 9.0% (75 mmol/mol).', { timeout: 15000 });
    await expect(result).toContainText('A fasting value or a single reading cannot be converted to A1C.');
  }
});

// Study table: 9% is 212 mg/dL and 11.8 mmol/L. By hand from the published equations:
// 0.09148 x 42 + 2.152 = 5.99416%, x 28.7 - 46.7 = 125.33 mg/dL. Glucose: 180.16 g/mol.
test('a1c-glucose: every unit', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [value, text] of [
    ['9 %', 'An A1C of 9% (75 mmol/mol) means an estimated average glucose of 212 mg/dL (11.8 mmol/L).'],
    ['42 mmol/mol', 'An A1C of 42 mmol/mol (6.0%) means an estimated average glucose of 125 mg/dL (7.0 mmol/L).'],
    ['180.16 mg/dl', 'An average glucose of 180.16 mg/dL (10 mmol/L) means an estimated A1C of 7.9%'],
    ['10 mmol/l', 'An average glucose of 10 mmol/L (180.2 mg/dL) means an estimated A1C of 7.9%'],
    ['1.83 g/L', '1.83 g/L = 183 mg/dL = 10.16 mmol/L'],
    ['1.83 g/L', 'means an estimated A1C of 8.0% (64 mmol/mol).'],
  ]) {
    await page.fill('#in-value', value);
    await expect(result).toContainText(text, { timeout: 15000 });
    await expect(result).not.toHaveClass(/error/);
    await expect(result).not.toContainText('Please check');
  }
});

test('a1c-glucose: unclear input is refused', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [value, message] of [
    ['7', '7% (A1C) or 7 mmol/L (average glucose)'],
    ['48', '48 mmol/mol (A1C) or 48 mg/dL (average glucose)'],
    ['48%', 'Did you mean 48 mmol/mol (A1C)'],
    ['53 mmol/L', 'Did you mean 53 mmol/mol (A1C)'],
    ['53 mmol', 'write mmol/mol for A1C or mmol/L for average glucose'],
    ['1,540 g/L', 'the comma can separate thousands or decimals'],
    ['7% (53 mmol/mol)', 'enter only one of them'],
    ['100 mg/dL fasting', 'a fasting value cannot be converted'],
    ['2.9%', 'an A1C must be from 3 to 20%'],
    ['20.1%', 'an A1C must be from 3 to 20%'],
  ]) {
    await page.fill('#in-value', value);
    await expect(result).toContainText(message, { timeout: 15000 });
    await expect(result).toHaveClass(/error/);
  }
});

test('a1c-glucose: notes', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [value, message] of [
    ['7,5%', '7,5 was read as 7.5, with a decimal comma'],
    ['4.5%', 'outside the study\'s published table, which covers 5 to 12%'],
    ['11%', 'Only 1.5% of the samples'],
    ['48 mg/dL', 'Did you mean 48 mmol/mol (A1C)?'],
    ['3%', 'less reliable'],
    ['20%', 'less reliable'],
  ]) {
    await page.fill('#in-value', value);
    await expect(result).toContainText(message, { timeout: 15000 });
    await expect(result).toContainText('Please check');
    await expect(result).not.toHaveClass(/error/);
  }
});

test('a1c-glucose: example chips', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [label, text] of [
    ['A1C 7%', '154 mg/dL (8.6 mmol/L)'],
    ['A1C 48 mmol/mol', '48 mmol/mol (6.5%)'],
    ['Average 154 mg/dL', '154 mg/dL (8.55 mmol/L) means an estimated A1C of 7.0%'],
    ['Average 8.6 mmol/L', '8.6 mmol/L (154.9 mg/dL) means an estimated A1C of 7.0%'],
  ]) {
    await page.getByRole('button', { name: label, exact: true }).click();
    await expect(result).toContainText(text, { timeout: 15000 });
    await expect(result).not.toContainText('Please check');
  }
});
