import { test, expect } from './fixtures';

const url = '/tools/ph-calc/';
const out = '#tool-output';

// https://www.albert.io/blog/ph-calculator/: 0.10 M acetic acid, Ka 1.8 × 10⁻⁵, has
// x = 1.33 × 10⁻³ and pH 2.88. More digits from Python's decimal module: 0.00133267, 7.50373e-12.
test('ph-calc: exact result', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await expect(result).toHaveText('');
  await page.selectOption('#in-from', 'weak_acid');
  await page.fill('#in-value', '0.10 M');
  await expect(result).toContainText('A weak acid needs its Ka or pKa', { timeout: 15000 });
  await page.fill('#in-constant', 'Ka 1.8e-5');
  await expect(result).toContainText('pH: 2.875', { timeout: 15000 });
  expect(await result.textContent()).toBe(
    [
      'pH: 2.875',
      'pOH: 11.125',
      '[H+]: 1.333 × 10⁻³ M',
      '[OH-]: 7.504 × 10⁻¹² M',
      'Solution: acidic',
      'Ionized: 1.333%',
      '',
      'Given: weak acid, 0.1 M, Ka 1.8 × 10⁻⁵ (pKa 4.745)',
      '',
      'Calculation:',
      '- Ka = x² ÷ (C − x), with C = 0.1 M and x = [H+]',
      '- x = (−Ka + √(Ka² + 4 × Ka × C)) ÷ 2 = 1.333 × 10⁻³ M',
      '- pH = −log10([H+]) = 2.875',
      '- pOH = 14 − pH = 11.125',
      '- [OH-] = 10⁻¹⁴ ÷ [H+] = 7.504 × 10⁻¹² M',
    ].join('\n'),
  );
});

// OpenStax, Chemistry 2e, example 14.6: 0.0125 M KOH has pOH 1.903 and pH 12.10.
test('ph-calc: deep link', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams({ from: 'strong_base', value: '0.0125 M', constant: 'none', ions: '1' })}`);
  await expect(page.locator(out)).toContainText('pH: 12.097\npOH: 1.903', { timeout: 15000 });
});

test('ph-calc: the examples for the CLI and the link work', async ({ page }) => {
  await page.goto(url);
  await expect(page.locator('.tool-cli-code').first()).toHaveText("gizza tool ph-calc \"ph\" 'value=7.4'");
  const link = (await page.locator('.tool-cli-code').filter({ hasText: /\/tools\/.*\?/ }).textContent()) ?? '';
  await page.goto(link.trim().slice(link.trim().indexOf('/tools/')));
  // 10^-7.4 = 3.98107e-8
  await expect(page.locator(out)).toContainText('[H+]: 3.981 × 10⁻⁸ M', { timeout: 15000 });
});

test('ph-calc: example chips replace each other', async ({ page }) => {
  await page.goto(url);
  for (const [name, texts] of [
    ['0.1 M acetic acid', ['pH: 2.875', 'Ionized: 1.333%']],
    ['pH 7.4', ['pOH: 6.600', 'Solution: basic']],
    // albert.io: 0.025 M Ba(OH)2 gives 0.050 M OH-
    ['0.025 M Ba(OH)2', ['[OH-]: 0.05 M', 'pH: 12.699']],
    // albert.io: 2.50 × 10⁻⁴ M has pH 3.602
    ['[H+] of 2.5e-4 M', ['pH: 3.602']],
    // √ formula by hand: x = 1.634 × 10⁻³
    ['0.15 M ammonia', ['pH: 11.213', '[OH-]: 1.634 × 10⁻³ M']],
    ['0.01 M HCl', ['pH: 2.000', '[OH-]: 1 × 10⁻¹² M']],
  ] as [string, string[]][]) {
    await page.getByRole('button', { name, exact: true }).click();
    for (const text of texts) await expect(page.locator(out)).toContainText(text, { timeout: 15000 });
  }
});

test('ph-calc: every kind of value', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [from, value, text] of [
    ['ph', '-1', '[H+]: 10 M'],
    ['poh', '5.70', '[OH-]: 1.995 × 10⁻⁶ M'],
    ['h', '1.2 x 10^-3', 'pH: 2.921'],
    ['oh', '48.2 µM', 'pOH: 4.317'],
    // aqion.de: 10⁻⁸ M HCl has pH 6.978
    ['strong_acid', '1e-8', 'pH: 6.978'],
    ['strong_base', '1 mM', 'pH: 11.000'],
    ['strong_acid', '30 M', 'activity'],
    ['strong_acid', '30.1 M', 'to 30 M'],
  ]) {
    await page.selectOption('#in-from', from);
    await page.fill('#in-value', value);
    await expect(result).toContainText(text, { timeout: 15000 });
  }
  await page.fill('#in-value', '0.05');
  await page.fill('#in-ions', '2');
  await expect(result).toContainText('Sulfuric acid releases the second one only partly', { timeout: 15000 });
});

// Python's decimal module with 50 digits, with and without the ions of water: 1e-5 M with
// Ka 1.8e-5 has pH 5.145 both ways, 1e-4 M with Ka 4.9e-10 has 6.615 instead of 6.655.
test('ph-calc: water is mentioned only if it changes the pH', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.selectOption('#in-from', 'weak_acid');
  await page.fill('#in-value', '1e-5 M');
  await page.fill('#in-constant', 'Ka 1.8e-5');
  await expect(result).toContainText('pH: 5.145', { timeout: 15000 });
  await expect(result).not.toContainText('water itself');
  await page.fill('#in-value', '1e-4 M');
  await page.fill('#in-constant', 'Ka 4.9e-10');
  await expect(result).toContainText('pH: 6.615', { timeout: 15000 });
  await expect(result).toContainText('the H+ from water itself counts');
});

test('ph-calc: two readings are refused or named', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [from, value, constant, text] of [
    ['ph', '7,4', '', '7,4 was read as 7.4'],
    ['ph', '7,400', '', 'could be 7400 or 7.400'],
    ['ph', '1e-5', '', 'could be a pH or a concentration'],
    ['ph', 'pH 0.05', '', 'pH: 0.050'],
    ['ph', '7.4', 'pKa 4', 'constant is used only for weak acids and bases'],
    ['h', '7.4', '', 'Write 7.4 M, or choose pH'],
    ['strong_acid', '5 m', '', 'molality or milli'],
    ['strong_acid', '10-3', '', '1e-3'],
    ['strong_acid', '0.1 M HCl', '', 'without the name'],
    ['strong_acid', 'é', '', 'is not a value'],
    ['strong_acid', '9'.repeat(101), '', 'at most 100 characters'],
    ['weak_acid', '0.1', '4.76', '4.76 was read as pKa'],
    ['weak_acid', '0.1', '0.5', 'could be Ka or pKa'],
    ['weak_acid', '0.1', 'Ka 4.76', 'write pKa 4.76'],
    ['weak_base', '0.1', '9.25', 'conjugate acid'],
    ['weak_base', '0.1', 'pKa 9.25', 'It was converted'],
  ]) {
    await page.selectOption('#in-from', from);
    await page.fill('#in-value', value);
    await page.fill('#in-constant', constant);
    await expect(result).toContainText(text, { timeout: 15000 });
  }
});
