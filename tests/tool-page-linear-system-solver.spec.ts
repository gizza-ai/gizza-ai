import { test, expect, fillLarge } from './fixtures';

const url = '/tools/linear-system-solver/';
const out = '#tool-output';

test('linear-system-solver: exact result text', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-system', '2x + 3y = 8\nx - y = 1');
  await expect(page.locator(out)).toContainText('exactly one solution', { timeout: 15000 });
  expect(await page.locator(out).textContent()).toBe(
    [
      'The system has exactly one solution.',
      '',
      'x = 11/5 = 2.2',
      'y = 6/5 = 1.2',
      '',
      'Determinant of A: -5',
      'Rank of A: 2 (2 unknowns)',
      'Condition number (1-norm): 4',
      '',
      'Your system, as it was read (2 equations, 2 unknowns)',
      '   x   y  |  b',
      '   2   3  |  8',
      '   1  -1  |  1',
    ].join('\n'),
  );
});

// NumPy manual, numpy.linalg.solve: [[1, 2], [3, 5]] and [1, 2] give [-1, 1]
test('linear-system-solver: deep link with A, b, digits and steps', async ({ page }) => {
  await page.goto(`${url}?system=${encodeURIComponent('[[1, 2], [3, 5]]')}&b=${encodeURIComponent('[1, 2]')}&digits=4&steps=true`);
  const result = page.locator(out);
  await expect(result).toContainText('x1 = -1\nx2 = 1\n', { timeout: 15000, useInnerText: true });
  await expect(result).toContainText('1. R2 = R2 - 3 × R1');
  await page.uncheck('#in-steps');
  await expect(result).not.toContainText('R2 = R2');
  await page.fill('#in-b', '1\n1/3');
  await expect(result).toContainText('x2 = 8/3 ≈ 2.667');
  await expect(result).toContainText('rounded to 4 significant digits');
});

test('linear-system-solver: the URL example on the page works', async ({ page }) => {
  await page.goto(url);
  const example = await page.getByText(/^\/tools\/linear-system-solver\/\?system=/).first().textContent();
  await page.goto(example!.trim());
  await expect(page.locator(out)).toContainText('x = 11/5 = 2.2', { timeout: 15000 });
});

// Solutions as published on Wikipedia: Gaussian elimination, Cramer's rule, System of linear equations
test('linear-system-solver: example chips replace each other', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  const chip = (name: string) => page.getByRole('button', { name, exact: true }).click();
  await chip('Three equations with steps');
  await expect(result).toContainText('x = 2\ny = 3\nz = -1\n', { timeout: 15000, useInnerText: true });
  await expect(result).toContainText('Steps (Gauss-Jordan');
  await chip('Matrix A and vector b');
  await expect(result).toContainText('x1 = 1\nx2 = -2\nx3 = -1\n', { useInnerText: true });
  await expect(result).not.toContainText('Steps');
  await chip('Infinitely many solutions');
  await expect(result).toContainText('x = -1 - 7 × z\ny = 2 + 3 × z\nz can be any number', { useInnerText: true });
  await chip('No solution');
  await expect(result).toContainText('Reason: equation 1 - equation 2 gives 0 = -1');
  await chip('Two equations');
  await expect(result).toContainText('x = 11/5 = 2.2');
});

test('linear-system-solver: ambiguous input is an error or gets a note', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [system, b, message] of [
    ['x + y = 1,500', '', 'could be a decimal comma, a thousands separator'],
    ['xy = 3', '', '"xy" could be one name or a product of unknowns'],
    ['x + X = 2', '', 'Both "X" and "x" are used'],
    ['1/2x = 3', '', 'read as a fraction times the unknown'],
    ['(1) x + y = 3\n(2) x - y = 1', '', '"(1)" before the first equation could be an equation number or a factor'],
    ['1) x + y = 3\n2) x - y = 1', '', 'x = 2\ny = 1\n'],
    ['2e-5x = 1', '', 'read as a number in scientific notation'],
    ['2 1\n1 3', '', 'The right-hand side b is missing'],
    ['2 1 5\n1 3 10', '', 'The last of the 3 columns was read as the right-hand side'],
    ['1,500, 2\n3,200, 4', '1\n2', 'some commas are followed by a space'],
    ['2 1\n1 3', '5 10 15', 'A has 2 rows but b has 3 numbers'],
    ['x + y = 3', '5', 'leave b empty'],
    ['x² = 4', '', 'powers are not supported'],
    ['x = 😀', '', '"😀" is not supported'],
  ]) {
    await page.fill('#in-b', b);
    await page.fill('#in-system', system);
    await expect(result).toContainText(message, { timeout: 15000, useInnerText: false });
  }
  await page.fill('#in-system', 'x = 1');
  await page.fill('#in-b', '');
  await page.fill('#in-digits', '16');
  await expect(result).toContainText('digits must be a whole number from 2 to 15');
});

// Expected values by substitution: 1 + 2·2 = 5 and 2 + 3·2 = 8; 9 x1 = 23.08 contradicts -8 x1 = -5
test('linear-system-solver: numbers in brackets are factors, and a bar needs no note', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const system of ['(1)x + (2)y = 5\n(2)x + (3)y = 8', '(1)*x + (2)*y = 5; (2)*x + (3)*y = 8']) {
    await page.fill('#in-system', '');
    await page.fill('#in-system', system);
    await expect(result).toContainText('x = 1\ny = 2\n', { timeout: 15000 });
  }
  await page.fill('#in-system', '9 | 23.08; -8 | -5; -82/10 | 6; 9 | 2/11; 97/12 | 1');
  await expect(result).toContainText('The system has no solution');
  await expect(result).not.toContainText('Note:');
});

test('linear-system-solver: size limits and layout', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  const matrix = (n: number) =>
    Array.from({ length: n }, (_, i) => Array.from({ length: n }, (_, j) => (i === j ? '3' : '1')).join(' ')).join('\n');
  // Every row adds up to 32, so all unknowns are 1.
  await page.fill('#in-b', Array(30).fill('32').join(' '));
  await fillLarge(page, '#in-system', matrix(30));
  await expect(result).toContainText('x30 = 1', { timeout: 30000 });
  // Wide results scroll inside their box; the page itself does not.
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
  expect(await result.evaluate((el) => el.scrollWidth > el.clientWidth)).toBe(true);
  await page.fill('#in-b', Array(31).fill('33').join(' '));
  await fillLarge(page, '#in-system', matrix(31));
  await expect(result).toContainText('The largest supported size is 30 of each', { timeout: 15000 });
  await fillLarge(page, '#in-system', `x = 1${' '.repeat(20000)}`);
  await expect(result).toContainText('system is longer than 20000 characters');
});
