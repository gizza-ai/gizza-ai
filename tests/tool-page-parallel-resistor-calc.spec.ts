import { test, expect } from './fixtures';

const url = '/tools/parallel-resistor-calc/';
const out = '#tool-output';
const late = { timeout: 15000 };

// 100 × 220 ÷ 320 = 68.75, and 220 ÷ 320 = 68.75%
test('parallel-resistor-calc: exact result, and a second value is asked for', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-values', '100');
  await expect(result).toContainText('There is only one value, 100 Ω', late);
  await expect(result).not.toHaveClass(/error/);
  await page.fill('#in-values', '100\n220 Ω');
  await expect(result).toContainText('68.75 Ω', late);
  expect(await result.textContent()).toBe(
    [
      'Total resistance: 68.75 Ω (2 resistors in parallel)',
      '',
      '1/R = 1/(100 Ω) + 1/(220 Ω)',
      '',
      'Share of the current',
      'R1  100 Ω  68.75%',
      'R2  220 Ω  31.25%',
    ].join('\n'),
  );
  await page.selectOption('#in-connection', 'series');
  await expect(result).toContainText('Total resistance: 320 Ω (2 resistors in series)', late);
});

// 1/75 − 1/100 = 1/300
test('parallel-resistor-calc: deep link with a target', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams({ values: '100', target: '75R' })}`);
  await expect(page.locator(out)).toContainText('Resistor to add in parallel: 300 Ω. With 100 Ω the total is 75 Ω.', late);
});

test('parallel-resistor-calc: example chips replace each other', async ({ page }) => {
  await page.goto(url);
  for (const [name, text] of [
    ['Turn 100 Ω into 75 Ω', 'Resistor to add in parallel: 300 Ω'],
    // 10 × 22 ÷ 32 = 6.875
    ['Two capacitors in series', 'Total capacitance: 6.875 µF'],
    ['Three resistors in parallel', 'Total resistance: about 2.79158 kΩ'],
  ]) {
    await page.getByRole('button', { name, exact: true }).click();
    await expect(page.locator(out)).toContainText(text, late);
  }
});

test('parallel-resistor-calc: unclear input is refused or named', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [values, message] of [
    ['1,500, 220', '"1,500" has a comma between digits'],
    ['1 100', 'has a space between numbers'],
    ['4E7, 100', 'contains an E'],
    ['100 + 220', '+ stands for series'],
    ['10 µF, 22 µF', 'Choose capacitor'],
  ]) {
    await page.fill('#in-values', values);
    await expect(result).toContainText(message, late);
    await expect(result).toHaveClass(/error/);
  }
  await page.fill('#in-values', '10m, 1M');
  await expect(result).toContainText('10m read as milliohms', late);
  await expect(result).not.toHaveClass(/error/);
  await page.fill('#in-values', '100');
  await page.fill('#in-target', '120');
  await expect(result).toContainText('A target of 120 Ω is not possible in parallel', late);
});
