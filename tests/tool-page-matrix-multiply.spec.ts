import { test, expect, fillLarge } from './fixtures';

const url = '/tools/matrix-multiply/';
const out = '#tool-output';

test('matrix-multiply: exact result text with steps', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-a', '1 2\n3 4');
  await page.fill('#in-b', '5 6\n7 8');
  await page.check('#in-steps');
  await expect(page.locator(out)).toContainText('3 × 6 + 4 × 8 = 50', { timeout: 15000 });
  expect(await page.locator(out).textContent()).toBe(
    [
      'A (2 × 2) × B (2 × 2) = 2 × 2 matrix',
      '',
      'Result',
      '   19  22',
      '   43  50',
      '',
      'Steps (row of the first matrix times column of the second)',
      'Row 1, column 1: 1 × 5 + 2 × 7 = 19',
      'Row 1, column 2: 1 × 6 + 2 × 8 = 22',
      'Row 2, column 1: 3 × 5 + 4 × 7 = 43',
      'Row 2, column 2: 3 × 6 + 4 × 8 = 50',
      '',
      'A, as it was read (2 × 2)',
      '   1  2',
      '   3  4',
      '',
      'B, as it was read (2 × 2)',
      '   5  6',
      '   7  8',
    ].join('\n'),
  );
});

// Wikipedia, Matrix multiplication, "Resource allocation in economics"
test('matrix-multiply: deep link', async ({ page }) => {
  const [a, b] = ['[[1,0,1],[2,1,1],[0,1,1],[1,1,2]]', '[[1,2,1],[2,3,1],[4,2,2]]'].map(encodeURIComponent);
  await page.goto(`${url}?a=${a}&b=${b}&digits=4`);
  const result = page.locator(out);
  await expect(result).toContainText('A (4 × 3) × B (3 × 3) = 4 × 3 matrix', { timeout: 15000 });
  expect(await result.textContent()).toContain('Result\n    5  4  3\n    8  9  5\n    6  5  3\n   11  9  6\n');
});

test('matrix-multiply: every transpose choice', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-a', '1 2\n3 4');
  await page.fill('#in-b', '5 6\n7 8');
  for (const [choice, title, rows] of [
    ['a', 'Aᵀ (2 × 2) × B', '   26  30\n   38  44\n'],
    ['b', 'A (2 × 2) × Bᵀ', '   17  23\n   39  53\n'],
    ['both', 'Aᵀ (2 × 2) × Bᵀ', '   23  31\n   34  46\n'],
    ['none', 'A (2 × 2) × B', '   19  22\n   43  50\n'],
  ]) {
    await page.selectOption('#in-transpose', choice);
    await expect(result).toContainText(title, { timeout: 15000 });
    expect(await result.textContent()).toContain(`Result\n${rows}`);
  }
});

test('matrix-multiply: example chips replace each other', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.getByRole('button', { name: '2 × 3 times 3 × 2' }).click();
  await expect(result).toContainText('4 × 8 + 5 × 10 + 6 × 12 = 154', { timeout: 15000 });
  await page.getByRole('button', { name: 'Power: Markov chain after 10 steps' }).click();
  await expect(result).toContainText('A^10 = 2 × 2 matrix');
  // 5/6 + 0.4^10 / 6 = 0.8333508...
  await expect(result).toContainText('0.833351');
  await expect(result).toContainText('rounded to 6 significant digits');
  await page.getByRole('button', { name: 'Matrix times vector' }).click();
  await expect(result).toContainText('A (2 × 3) × B (3 × 1) = 2 × 1 matrix');
  await expect(result).not.toContainText('Steps');
  await page.getByRole('button', { name: 'Fractions' }).click();
  await expect(result).toContainText('47/30');
});

test('matrix-multiply: messages say how to fix the input', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-b', '1 2\n3 4');
  for (const [a, message] of [
    ['1 2 3\n4 5 6', 'A is 2 × 3 and B is 2 × 2 (rows × columns)'],
    ['1,500, 2\n3 4', 'unclear which ones belong to numbers'],
    ['1 a\n2 3', 'A, row 1, column 2: "a" is not a number'],
    ['1 😀\n2 3', '"😀" is not a number'],
    ['1 2\n3', 'row 1 has 2 and row 2 has 1'],
    ['[[1,2],[3,4]] * [[5,6],[7,8]]', 'more than one matrix in A'],
  ]) {
    await page.fill('#in-a', a);
    await expect(result).toContainText(message, { timeout: 15000 });
  }
  // Two readings that both fit: the result says which one was used.
  await page.fill('#in-a', '1 0\n0 1');
  await page.fill('#in-b', '1,500\n2,300');
  await expect(result).toContainText('Note: In B, "1,500" was read as two entries');
  await page.fill('#in-power', '2');
  await expect(result).toContainText('but B is given too');
  await page.fill('#in-b', '');
  await expect(result).toContainText('A^2 = 2 × 2 matrix');
  await page.fill('#in-power', '1001');
  await expect(result).toContainText('power must be a whole number from 0 to 1000');
  await page.fill('#in-power', '2');
  await page.fill('#in-digits', '16');
  await expect(result).toContainText('digits must be a whole number from 2 to 15');
});

test('matrix-multiply: size limits and layout', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  const matrix = (n: number) => Array.from({ length: n }, () => Array(n).fill('2').join(' ')).join('\n');
  await fillLarge(page, '#in-a', matrix(50));
  await fillLarge(page, '#in-b', matrix(50));
  await expect(result).toContainText('A (50 × 50) × B (50 × 50) = 50 × 50 matrix', { timeout: 30000 });
  await expect(result).toContainText('200  200');
  // Wide results scroll inside their box; the page itself does not.
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
  expect(await result.evaluate((el) => el.scrollWidth > el.clientWidth)).toBe(true);
  await fillLarge(page, '#in-a', matrix(51));
  await expect(result).toContainText('The largest supported size is 50 × 50', { timeout: 15000 });
  await fillLarge(page, '#in-a', `1${' '.repeat(20000)}`);
  await expect(result).toContainText('A is longer than 20000 characters');
});
