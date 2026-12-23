import { test, expect, fillLarge } from './fixtures';

const url = '/tools/sudoku-solver/';
const out = '#tool-output';

// Puzzle and solution shown in Wikipedia, "Sudoku".
const wiki = '53..7....6..195....98....6.8...6...34..8.3..17...2...6.6....28....419..5....8..79';
const wikiSolved = '534678912672195348198342567859761423426853791713924856961537284287419635345286179';
const wikiGrid = [
  '5 3 4 | 6 7 8 | 9 1 2',
  '6 7 2 | 1 9 5 | 3 4 8',
  '1 9 8 | 3 4 2 | 5 6 7',
  '------+-------+------',
  '8 5 9 | 7 6 1 | 4 2 3',
  '4 2 6 | 8 5 3 | 7 9 1',
  '7 1 3 | 9 2 4 | 8 5 6',
  '------+-------+------',
  '9 6 1 | 5 3 7 | 2 8 4',
  '2 8 7 | 4 1 9 | 6 3 5',
  '3 4 5 | 2 8 6 | 1 7 9',
].join('\n');

const cell = (r: number, c: number) => `Row ${r}, column ${c}`;

test('sudoku-solver: deep link', async ({ page }) => {
  await page.goto(`${url}?puzzle=${wiki}`);
  await expect(page.locator(out)).toContainText('exactly one solution', { timeout: 15000 });
  const text = (await page.locator(out).textContent()) ?? '';
  expect(text).toContain(wikiGrid);
  expect(text).toContain(`One line: ${wikiSolved}\n`);
  // The grid shows the clues, not the solution.
  await expect(page.getByLabel(cell(1, 1), { exact: true })).toHaveValue('5');
  await expect(page.getByLabel(cell(1, 3), { exact: true })).toHaveValue('');
  await expect(page.getByLabel(cell(9, 9), { exact: true })).toHaveValue('9');
});

test('sudoku-solver: typing into the grid', async ({ page }) => {
  await page.goto(url);
  await expect(page.locator(out)).toBeHidden();
  await page.getByLabel(cell(1, 1), { exact: true }).click();
  await page.keyboard.type(wiki.replaceAll('.', '0'));
  await expect(page.locator(out)).toContainText(wikiSolved, { timeout: 15000 });
  await expect(page.locator('#in-puzzle')).toHaveValue(wiki.match(/.{9}/g)!.join('\n'));

  // A repeated digit is named; Backspace takes it out again.
  await page.getByLabel(cell(1, 3), { exact: true }).click();
  await page.keyboard.type('5');
  await expect(page.locator(out)).toContainText('5 is in row 1 2 times (r1c1, r1c3)');
  await page.getByLabel(cell(1, 3), { exact: true }).click();
  await page.keyboard.press('Backspace');
  await expect(page.locator(out)).toContainText(wikiSolved);

  await page.locator('#tool-reset').click();
  await expect(page.locator(out)).toBeHidden();
  await expect(page.getByLabel(cell(1, 1), { exact: true })).toHaveValue('');
});

test('sudoku-solver: pasted spreadsheet rows', async ({ page }) => {
  await page.goto(url);
  const rows = wiki.match(/.{9}/g)!.map((r) => [...r].map((c) => (c === '.' ? '' : c)).join('\t'));
  await page.fill('#in-puzzle', rows.join('\n'));
  await expect(page.locator(out)).toContainText(wikiSolved, { timeout: 15000 });
  await expect(page.getByLabel(cell(2, 1), { exact: true })).toHaveValue('6');
});

test('sudoku-solver: steps and hint', async ({ page }) => {
  await page.goto(url);
  await page.getByRole('button', { name: 'Hint only' }).click();
  await expect(page.locator(out)).toContainText('Next digit:', { timeout: 15000 });
  const hint = (await page.locator(out).textContent()) ?? '';
  expect(hint).not.toContain('One line');
  const [, r, c, d] = hint.match(/r(\d)c(\d) = (\d):/)!;
  expect(wikiSolved[(+r - 1) * 9 + +c - 1]).toBe(d);

  await page.selectOption('#in-show', 'steps');
  await expect(page.locator(out)).toContainText('\n51. ');
  // First puzzle of norvig.com/top95.txt, solved with norvig.com/sudoku.py.
  await page.getByRole('button', { name: 'Hard puzzle, explained' }).click();
  await expect(page.locator(out)).toContainText('417369825632158947958724316825437169791586432346912758289643571573291684164875293');
  await expect(page.locator(out)).toContainText('Locked candidates: ');
});

test('sudoku-solver: several solutions and none', async ({ page }) => {
  await page.goto(url);
  // Count from norvig.com/sudoku.py with search() changed to visit every branch.
  await page.getByRole('button', { name: 'Puzzle with 3 solutions' }).click();
  await expect(page.locator(out)).toContainText('No single answer: this grid has 3 solutions.', { timeout: 15000 });
  await expect(page.locator(out)).toContainText('Example 2:');
  // "The impossible puzzle", norvig.com/sudoku.html
  await page.fill('#in-puzzle', '.....5.8....6.1.43..........1.5........1.6...3.......553.....61........4.........');
  await expect(page.locator(out)).toContainText('This Sudoku has no solution');
  // One wrong entry: r1c3 is 4 in the solution.
  await page.fill('#in-puzzle', wiki.replace('53.', '531'));
  await expect(page.locator(out)).toContainText('1 at r1c3');
});

test('sudoku-solver: errors say how to fix the input', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-puzzle', wiki.slice(0, 80));
  await expect(result).toContainText('Found 80 cells, but a 9x9 Sudoku has 81.', { timeout: 15000 });
  await expect(page.getByLabel(cell(1, 1), { exact: true })).toBeDisabled();
  await page.fill('#in-puzzle', wiki.replace('.', 'é'));
  await expect(result).toContainText('Unexpected character "é" in line 1.');
  await page.fill('#in-puzzle', wiki.replaceAll('.', ''));
  await expect(result).toContainText('the empty cells are not marked');
  await fillLarge(page, '#in-puzzle', '.'.repeat(10001));
  await expect(result).toContainText('10001 characters long; the limit is 10000');
  await page.fill('#in-puzzle', wiki);
  await expect(result).toContainText(wikiSolved);
  await expect(page.getByLabel(cell(1, 1), { exact: true })).toBeEnabled();
});
