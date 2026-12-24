import { test, expect, fillLarge } from './fixtures';

const url = '/tools/matrix-inverse/';
const out = '#tool-output';

test('matrix-inverse: exact result text', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-matrix', '4 7\n2 6');
  await expect(page.locator(out)).toContainText('The matrix is invertible.', { timeout: 15000 });
  expect(await page.locator(out).textContent()).toBe(
    [
      'The matrix is invertible.',
      '',
      'Inverse (exact)',
      '    3/5  -7/10',
      '   -1/5    2/5',
      '',
      'Inverse (decimal)',
      '    0.6  -0.7',
      '   -0.2   0.4',
      '',
      'Determinant: 10',
      'Rank: 2 of 2',
      'Condition number (1-norm): 14.3',
      '',
      'Your matrix, as it was read (2 × 2)',
      '   4  7',
      '   2  6',
    ].join('\n'),
  );
});

// MathWorks documentation of inv: 0.8824 -0.1176 0.1961 in the first row
test('matrix-inverse: deep link with digits and steps', async ({ page }) => {
  await page.goto(`${url}?matrix=${encodeURIComponent('[1 0 2; -1 5 0; 0 3 -9]')}&digits=4&steps=true`);
  const result = page.locator(out);
  await expect(result).toContainText('0.8824  -0.1176', { timeout: 15000 });
  await expect(result).toContainText('0.1961');
  await expect(result).toContainText('rounded to 4 significant digits');
  await expect(result).toContainText('1. R2 = R2 + R1');
  await page.uncheck('#in-steps');
  await expect(result).not.toContainText('R2 = R2');
});

test('matrix-inverse: example chips replace each other', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.getByRole('button', { name: '3 × 3 with steps' }).click();
  await expect(result).toContainText('Steps (Gauss-Jordan', { timeout: 15000 });
  await page.getByRole('button', { name: 'Singular' }).click();
  await expect(result).toContainText('The matrix is singular: it has no inverse.');
  await expect(result).toContainText('Reason: row 3 = -row 1 + 2 × row 2');
  await expect(result).not.toContainText('Steps');
  await page.getByRole('button', { name: 'Fractions (Hilbert matrix)' }).click();
  // Known inverse of the 3 x 3 Hilbert matrix: 9 -36 30; -36 192 -180; 30 -180 180
  await expect(result).toContainText('192  -180');
  await expect(result).toContainText('Determinant: 1/2160');
  await page.getByRole('button', { name: '2 × 2' }).click();
  await expect(result).toContainText('-7/10');
});

// NumPy manual, numpy.linalg.inv: floating-point code misses that this one is singular
test('matrix-inverse: singular matrix that rounding hides, as a nested list', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-matrix', '[[2,4,6],[2,0,2],[6,8,14]]');
  await expect(page.locator(out)).toContainText('Reason: row 3 = 2 × row 1 + row 2', { timeout: 15000 });
});

test('matrix-inverse: errors say how to fix the input', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [matrix, message] of [
    ['1 2 3\n4 5 6', 'This matrix has 2 rows and 3 columns'],
    ['1 2 3 4', 'There is only one row, with 4 entries'],
    ['1,500 2\n3 4', '"500 2" is not one number'],
    ['1,5, 2,3\n4,5, 6,7', 'write decimals with a point'],
    ['1 a\n2 3', 'Row 1, column 2: "a" is not a number'],
    ['1 😀\n2 3', '"😀" is not a number'],
    ['1 2 | 1 0\n3 4 | 0 1', 'For an augmented matrix'],
  ]) {
    await page.fill('#in-matrix', matrix);
    await expect(result).toContainText(message, { timeout: 15000 });
  }
  await page.fill('#in-matrix', '1 2\n3 4');
  await page.fill('#in-digits', '16');
  await expect(result).toContainText('digits must be a whole number from 2 to 15');
});

test('matrix-inverse: size limits and layout', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  const matrix = (n: number) =>
    Array.from({ length: n }, (_, i) => Array.from({ length: n }, (_, j) => (i === j ? '3' : '1')).join(' ')).join('\n');
  await fillLarge(page, '#in-matrix', matrix(30));
  await expect(result).toContainText('Rank: 30 of 30', { timeout: 30000 });
  // Wide results scroll inside their box; the page itself does not.
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
  expect(await result.evaluate((el) => el.scrollWidth > el.clientWidth)).toBe(true);
  await fillLarge(page, '#in-matrix', matrix(31));
  await expect(result).toContainText('The largest supported size is 30 × 30', { timeout: 15000 });
  await fillLarge(page, '#in-matrix', `1${' '.repeat(20000)}`);
  await expect(result).toContainText('longer than 20000 characters');
});
