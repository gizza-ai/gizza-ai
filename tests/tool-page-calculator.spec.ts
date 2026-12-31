import { test, expect } from './fixtures';

// Expected values: Python integers, decimal and fractions, e.g. 10**20,
// Decimal("0.000001") * Decimal("0.0000001") and Fraction("1.38e-23") * 300.
const results: [string, string][] = [
  ['2 + 2 * 3', '8'],
  ['10^20', '100000000000000000000'],
  ['123456789*987654321', '121932631112635269'],
  ['1e19/3', '3.33333333333333e+18'],
  ['0.000001*0.0000001', '1e-13'],
  ['100.3-100.2', '0.1'],
  ['sin(pi)', '0'],
  ['.5+.5', '1'],
  ['7×6−8÷2', '38'],
  ['1.38e-23*(273+27)', '4.14e-21'],
  ['6.626e-34*3e8/(500e-9) - 3.2e-19', '7.756e-20'],
  ['signum(5-5)', '0'],
  ['3e15/7', '428571428571429'],
  ['round(1.005*100)/100', '1.01'],
];

const errors: [string, string][] = [
  ['2(3+4)', '2*(3+4)'],
  ['1,000+1', '1000, not 1,000'],
  ['log(100)', 'ln(100)/ln(10)'],
  ['50%', '50/100'],
  ['1/0', 'division by zero'],
  ['50% of 200', '50/100*200'],
  ['5 % 0', 'remainder by zero'],
];

test('calculator shows correct digits for large, small and typographic input', async ({ page }) => {
  await page.goto('/tools/calculator/');
  for (const [expr, want] of results) {
    await page.fill('#in-expr', expr);
    await expect(page.locator('#tool-output')).toHaveText(want);
  }
});

test('calculator errors say what to type instead', async ({ page }) => {
  await page.goto('/tools/calculator/');
  for (const [expr, fix] of errors) {
    await page.fill('#in-expr', expr);
    await expect(page.locator('#tool-output')).toHaveClass(/error/);
    await expect(page.locator('#tool-output')).toContainText(fix);
  }
});
