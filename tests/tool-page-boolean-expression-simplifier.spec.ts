import { test, expect, fillLarge } from './fixtures';

const url = '/tools/boolean-expression-simplifier/';
const out = '#tool-output';

// Wikipedia, "Quine-McCluskey algorithm": BC'D' + AB' + AC and BC'D' + AD' + AC,
// prime implicants BC'D' and AC essential
test('boolean-expression-simplifier: exact report', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-variables', 'A, B, C, D');
  await page.fill('#in-expression', 'm(4,8,10,11,12,15) + d(9,14)');
  await expect(page.locator(out)).toContainText("AB' + AC + BC'D'", { timeout: 15000 });
  expect(await page.locator(out).textContent()).toBe(
    [
      'Simplest sum of products (3 terms, 7 literals):',
      "  AB' + AC + BC'D'",
      'Just as short:',
      "  AC + AD' + BC'D'",
      '',
      'Simplest product of sums (3 factors, 6 literals):',
      "  (A + B)(A + C')(C + D')",
      '',
      "Read as: Σm(4, 8, 10, 11, 12, 15) with don't-cares d(9, 14); all other rows",
      '  are 0',
      'Variables: A, B, C, D (A is the highest bit of the row numbers)',
      'Rows that are 1: 4, 8, 10, 11, 12, 15',
      "Don't-care rows: 9, 14",
      '',
      "The two forms differ on some don't-care rows. They agree on all other rows.",
      '',
      "Karnaugh map (X is a don't-care)",
      'Rows: A B. Columns: C D.',
      '   | 00 01 11 10',
      '---+------------',
      '00 |  0  0  0  0',
      '01 |  1  0  0  0',
      '11 |  1  0  1  X',
      '10 |  1  X  1  1',
      '',
      'Prime implicants: 4, 2 essential',
      '  AC     1-1-  rows 10, 11, 14, 15  essential',
      "  BC'D'  -100  rows 4, 12  essential",
      "  AB'    10--  rows 8, 9, 10, 11",
      "  AD'    1--0  rows 8, 10, 12, 14",
    ].join('\n'),
  );
});

// sympy 1.14: simplify_logic of ~(A & B) | (C & ~D) is ~A | ~B | (C & ~D),
// and as cnf (C | ~A | ~B) & (~A | ~B | ~D)
test('boolean-expression-simplifier: deep link and notations', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams({ expression: '!(A & B) | (C & !D)', notation: 'words' })}`);
  const result = page.locator(out);
  await expect(result).toContainText('NOT A OR NOT B OR (C AND NOT D)', { timeout: 15000 });
  await expect(result).toContainText('(NOT A OR NOT B OR C) AND (NOT A OR NOT B OR NOT D)');
  await page.selectOption('#in-notation', 'code');
  await expect(result).toContainText('!A || !B || (C && !D)');
  await page.selectOption('#in-notation', 'algebra');
  await expect(result).toContainText("(A' + B' + C)(A' + B' + D')");
});

test('boolean-expression-simplifier: example chips replace each other', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  // The consensus theorem: BC is redundant
  await page.getByRole('button', { name: "AB + A'C + BC" }).click();
  await expect(result).toContainText("Simplest sum of products (2 terms, 4 literals):\n  AB + A'C\n", { timeout: 15000 });
  await page.getByRole('button', { name: 'Condition in code' }).click();
  await expect(result).toContainText('a || (b && c)');
  // Wikipedia, "Karnaugh map"
  await page.getByRole('button', { name: 'Maxterms' }).click();
  await expect(result).toContainText("(A + B)(A + C)(B' + C' + D')");
  await page.getByRole('button', { name: "Minterms with don't-cares" }).click();
  await expect(result).toContainText("AC + AD' + BC'D'");
});

test('boolean-expression-simplifier: letters, don\'t-cares and errors', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-expression', "AB + A'C");
  await expect(result).toContainText('turn on "single_letters"', { timeout: 15000 });
  await page.check('#in-single_letters');
  await expect(result).toContainText('Read as: (A ∧ B) ∨ (¬A ∧ C)');
  await page.uncheck('#in-single_letters');
  await expect(result).toContainText('could be one variable or A AND B');
  await page.fill('#in-expression', 'A & B');
  await page.fill('#in-dont_cares', '1');
  await expect(result).toContainText('Simplest sum of products (1 term, 1 literal):\n  B\n');
  await page.fill('#in-dont_cares', '');
  for (const [expression, message] of [
    ['1, 3, 5', 'Write row numbers as m(1, 3, 5)'],
    ['m(1,2) + d(2)', 'In both lists: 2.'],
    ['m(1,023)', 'without leading zeros'],
    ['A OR B XOR C', '(A OR B) XOR C, or A OR (B XOR C)'],
    ['A & 😀', '"😀" is not expected'],
    ['m(-1)', '"-1" is not a row number or a range'],
    ['I0.0 AND I0.1', '"I0.0" could be one value or I0 AND 0'],
    ['a·b + ā', '"ā" could be NOT or a letter of its own'],
    ['A and notB', 'notB is read as one variable. If it contains the operator NOT, put spaces'],
  ]) {
    await page.fill('#in-expression', expression);
    await expect(result).toContainText(message);
  }
});

// HiGHS (scipy 1.18.1, milp): the cheapest covers have 27 terms and 133 literals, and 25 and 175
test('boolean-expression-simplifier: minimum of a function without an easy proof', async ({ page }) => {
  await page.goto(url);
  const rows = Array.from({ length: 128 }, (_, i) => i).filter((i) => i % 5 < 4);
  await page.fill('#in-variables', 'A, B, C, D, E, F, G');
  await page.fill('#in-expression', `m(${rows.join(',')})`);
  const result = page.locator(out);
  await expect(result).toContainText('Simplest sum of products (27 terms, 133 literals)', { timeout: 20000 });
  await expect(result).toContainText('Simplest product of sums (25 factors, 175 literals)');
});

test('boolean-expression-simplifier: size limits', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  const names = Array.from({ length: 11 }, (_, i) => `x${i + 1}`);
  await fillLarge(page, '#in-expression', names.slice(0, 10).join(' | '));
  await expect(result).toContainText('(10 terms, 10 literals)', { timeout: 15000 });
  await fillLarge(page, '#in-expression', names.join(' | '));
  await expect(result).toContainText('There are 11 variables');
  await fillLarge(page, '#in-expression', `m(${Array.from({ length: 1023 }, (_, i) => i).join(',')})`);
  await expect(result).toContainText('Simplest product of sums (1 factor, 10 literals)');
  await fillLarge(page, '#in-expression', `m(1${' '.repeat(7997)})`);
  await expect(result).toContainText('longer than 8000 characters');
});
