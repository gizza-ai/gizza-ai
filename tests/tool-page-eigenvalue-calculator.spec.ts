import { test, expect, fillLarge } from './fixtures';

const url = '/tools/eigenvalue-calculator/';
const out = '#tool-output';

// Wikipedia, Eigenvalues and eigenvectors: [4 1; 6 3] has 1 with (b, -3b) and 6 with (a, 2a)
test('eigenvalue-calculator: exact result text', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-matrix', '4 1\n6 3');
  await expect(page.locator(out)).toContainText('Both eigenvalues are real.', { timeout: 15000 });
  expect(await page.locator(out).textContent()).toBe(
    [
      'Both eigenvalues are real.',
      '',
      'Eigenvalues',
      '  λ1 = 1',
      '  λ2 = 6',
      '',
      'Eigenvectors',
      '  for λ1 = 1',
      '    (1, -3)',
      '  for λ2 = 6',
      '    (1, 2)',
      'Scale: whole numbers without a common divisor, with a positive first',
      '  nonzero entry. Any multiple of an eigenvector, except by 0, is an',
      '  eigenvector too.',
      '',
      'Characteristic polynomial, det(λI - A)',
      '  λ^2 - 7λ + 6',
      '  = (λ - 1)(λ - 6)',
      '',
      'Trace: 7',
      'Determinant: 6',
      'Diagonalizable: yes',
      '',
      'Your matrix, as it was read (2 × 2)',
      '   4  1',
      '   6  3',
    ].join('\n'),
  );
});

// NumPy manual, numpy.linalg.eig: [[1, -1], [1, 1]]
test('eigenvalue-calculator: deep link with length 1 and digits', async ({ page }) => {
  await page.goto(`${url}?matrix=${encodeURIComponent('[[1, -1], [1, 1]]')}&eigenvectors=unit&digits=8`);
  const result = page.locator(out);
  await expect(result).toContainText('λ1 = 1 + i', { timeout: 15000 });
  await expect(result).toContainText('(0.70710678, -0.70710678i)');
  await expect(result).toContainText('(0.70710678, 0.70710678i)');
  await expect(result).toContainText('Scale: length 1');
  await page.selectOption('#in-eigenvectors', 'none');
  await expect(result).not.toContainText('Eigenvectors');
  await expect(result).toContainText('λ2 = 1 - i');
  await page.selectOption('#in-eigenvectors', 'simple');
  await expect(result).toContainText('(i, 1)');
});

test('eigenvalue-calculator: example chips replace each other', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.getByRole('button', { name: 'Complex pair' }).click();
  await expect(result).toContainText('λ2 = (-1 + i√3)/2 ≈ -0.5 + 0.8660254038i', { timeout: 15000 });
  await expect(result).toContainText('1 eigenvalue is real and 2 are complex.');
  // MathWorks documentation of eig: this matrix has 3 three times and one eigenvector
  await page.getByRole('button', { name: 'Defective' }).click();
  await expect(result).toContainText('λ1 = 3  (multiplicity 3)');
  await expect(result).toContainText('only 1 independent');
  await expect(result).toContainText('no, the matrix is defective');
  await page.getByRole('button', { name: 'Symmetric, length 1' }).click();
  await expect(result).toContainText('(0.408248, 0.408248, -0.816497)');
  await expect(result).toContainText('right angles');
  await page.getByRole('button', { name: '2 × 2' }).click();
  await expect(result).toContainText('λ2 = 6');
});

test('eigenvalue-calculator: errors say how to fix the input', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [matrix, message] of [
    ['1 2 3\n4 5 6', 'This matrix has 2 rows and 3 columns'],
    ['1 2 3 4', 'There is only one row, with 4 entries'],
    ['1,500 2\n3 4', '"500 2" is not one number'],
    ['4-λ 1\n6 3-λ', 'not A - λI'],
    ['2i 1\n0 1', 'The entries must be real numbers'],
    ['1 😀\n2 3', '"😀" is not a number'],
  ]) {
    await page.fill('#in-matrix', matrix);
    await expect(result).toContainText(message, { timeout: 15000 });
  }
  await page.fill('#in-matrix', '1 2\n3 4');
  await page.fill('#in-digits', '16');
  await expect(result).toContainText('digits must be a whole number from 2 to 15');
});

test('eigenvalue-calculator: size limits and layout', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  // Ones everywhere and 3 on the diagonal: eigenvalues 2 (n - 1 times) and n + 2
  const matrix = (n: number) =>
    Array.from({ length: n }, (_, i) => Array.from({ length: n }, (_, j) => (i === j ? '3' : '1')).join(' ')).join('\n');
  await fillLarge(page, '#in-matrix', matrix(20));
  await expect(result).toContainText('λ1 = 2  (multiplicity 19)', { timeout: 30000 });
  await expect(result).toContainText('λ2 = 22');
  // Wide results scroll inside their box; the page itself does not.
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
  await fillLarge(page, '#in-matrix', matrix(21));
  await expect(result).toContainText('The largest supported size is 20 × 20', { timeout: 15000 });
  await fillLarge(page, '#in-matrix', `1${' '.repeat(20000)}`);
  await expect(result).toContainText('longer than 20000 characters');
});
