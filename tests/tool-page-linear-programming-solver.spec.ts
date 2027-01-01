import { test, expect, fillLarge } from './fixtures';

// Expected values: scipy.optimize.linprog (HiGHS) of SciPy 1.18.1, run on the same problems.
const url = '/tools/linear-programming-solver/';
const out = '#tool-output';

test('linear-programming-solver: exact text', async ({ page }) => {
  await page.goto(url);
  await expect(page.locator('#in-variables')).toHaveValue('nonnegative');
  await page.fill('#in-problem', 'max 3x + 5y\nx + 2y <= 14\n3x - y >= 0\nx - y <= 2');
  await expect(page.locator(out)).toContainText('Maximum = 38', { timeout: 15000 });
  expect(await page.locator(out).textContent()).toBe(
    'Optimal solution found.\n\nMaximum = 38\n\nx = 6\ny = 4\n\nThis is the only optimal solution.\n\n' +
      'Constraint    Left side  Slack        Shadow price\n' +
      'x + 2y <= 14  14         0 (binding)  8/3\n' +
      '3x - y >= 0   14         14           0\n' +
      'x - y <= 2    2          0 (binding)  1/3\n\n' +
      'Your problem, as it was read\nmaximize 3x + 5y\nAssumed: x, y >= 0. Add for example "x free" if it can be negative.',
  );
});

test('linear-programming-solver: example chips', async ({ page }) => {
  await page.goto(url);
  for (const [name, text] of [
    ['Two variables', 'Maximum = 38'],
    ['Product mix', 'Maximum = 2200'],
    ['Minimum cost diet', 'Minimum = 11.025'],
    ['Variable that can be negative', 'Minimum = -22'],
    ['Several optimal solutions', 'There are other optimal solutions'],
    ['No solution', 'the problem is infeasible'],
    ['Unbounded', 'the problem is unbounded'],
  ]) {
    await page.getByRole('button', { name, exact: true }).click();
    await expect(page.locator(out)).toContainText(text, { timeout: 15000 });
  }
});

test('linear-programming-solver: free variables change the answer', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-problem', 'min x + 2y; x + y >= -3; x - y <= 4');
  await expect(page.locator(out)).toContainText('Minimum = 0', { timeout: 15000 });
  await page.selectOption('#in-variables', 'free');
  await expect(page.locator(out)).toContainText('Minimum = -13/2 = -6.5');
  await expect(page.locator(out)).toContainText('Can be negative: x, y');
});

test('linear-programming-solver: deep link', async ({ page }) => {
  const query = new URLSearchParams({ problem: 'max x + y; x + 2y <= 2; 3x + y <= 2', variables: 'free' });
  await page.goto(`${url}?${query}`);
  await expect(page.locator(out)).toContainText('Maximum = 6/5 = 1.2', { timeout: 15000 });
  await expect(page.locator('#in-variables')).toHaveValue('free');
});

test('linear-programming-solver: unclear input', async ({ page }) => {
  await page.goto(url);
  for (const [problem, text] of [
    ['max x; x <= 1,500', 'could be a decimal comma, a thousands separator'],
    ['max xy; x <= 3; y <= 2', 'the product x*y'],
    ['max x; x <= -5', 'Add "x free"'],
    ['max x; x <= 5; x integer', 'integer programming'],
    ['x + y <= 4', 'There is no objective'],
  ]) {
    await page.fill('#in-problem', problem);
    await expect(page.locator(out)).toContainText(text, { timeout: 15000 });
    await expect(page.locator(out)).toHaveClass(/error/);
  }
});

test('linear-programming-solver: limits', async ({ page }) => {
  await page.goto(url);
  const sum = (n: number) => Array.from({ length: n }, (_, i) => `x${i + 1}`).join(' + ');
  const rows = (m: number) => Array.from({ length: m }, (_, i) => `x${(i % 20) + 1} <= ${i + 1}`).join('\n');
  // By hand: x1 to x20 reach 1 to 20, and the sum is limited to 100.
  await fillLarge(page, '#in-problem', `max ${sum(20)}\n${sum(20)} <= 100\n${rows(29)}`);
  await expect(page.locator(out)).toContainText('Maximum = 100', { timeout: 30000 });
  await fillLarge(page, '#in-problem', `max ${sum(21)}\nx1 <= 1`);
  await expect(page.locator(out)).toContainText('At most 20 are supported');
  await fillLarge(page, '#in-problem', `max x1\n${rows(31)}`);
  await expect(page.locator(out)).toContainText('At most 30 are supported');
});
