import { test, expect, fillLarge } from './fixtures';

const url = '/tools/truth-table-generator/';
const out = '#tool-output';

// Python 3.13: (a and b) or (not c) for a, b, c from 0 0 0 to 1 1 1 is 1 0 1 0 1 0 1 1
test('truth-table-generator: exact table', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-expression', '(A AND B) OR (NOT C)');
  await expect(page.locator(out)).toContainText('True in 5 of 8 rows.', { timeout: 15000 });
  expect(await page.locator(out).textContent()).toBe(
    [
      'Read as: (A AND B) OR NOT C',
      '',
      'A B C | (A AND B) OR NOT C',
      '------+-------------------',
      '0 0 0 | 1',
      '0 0 1 | 0',
      '0 1 0 | 1',
      '0 1 1 | 0',
      '1 0 0 | 1',
      '1 0 1 | 0',
      '1 1 0 | 1',
      '1 1 1 | 1',
      '',
      'True in 5 of 8 rows.',
      'Minterms: Σm(0, 2, 4, 6, 7)',
      'Maxterms: ΠM(1, 3, 5)',
    ].join('\n'),
  );
});

// Wikipedia, "Truth table", "Alternating method": F T F T T T T T from TTT to FFF
test('truth-table-generator: deep link sets every option', async ({ page }) => {
  const query = new URLSearchParams({
    expression: 'P→(Q∨R→(R→¬P))',
    values: 'T/F',
    order: 'true-first',
    format: 'csv',
  });
  await page.goto(`${url}?${query}`);
  await expect(page.locator(out)).toContainText('P,Q,R,', { timeout: 15000 });
  expect(await page.locator(out).textContent()).toBe(
    ['P,Q,R,P → ((Q ∨ R) → (R → ¬P))', 'T,T,T,F', 'T,T,F,T', 'T,F,T,F', 'T,F,F,T', 'F,T,T,T', 'F,T,F,T', 'F,F,T,T', 'F,F,F,T'].join('\n'),
  );
});

test('truth-table-generator: steps, Markdown and LaTeX', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-expression', '!(A | B)');
  await expect(result).toContainText('A B | ¬(A ∨ B)', { timeout: 15000 });
  await page.check('#in-steps');
  await expect(result).toContainText('A B | A ∨ B | ¬(A ∨ B)');
  await page.selectOption('#in-format', 'markdown');
  await expect(result).toContainText('| A | B | A ∨ B | ¬(A ∨ B) |');
  await page.uncheck('#in-steps');
  await expect(result).toContainText('| A | B | ¬(A ∨ B) |');
  await page.selectOption('#in-format', 'latex');
  await expect(result).toContainText('A & B & \\lnot (A \\lor B) \\\\ \\hline');
});

test('truth-table-generator: example chips replace each other', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.getByRole('button', { name: "Boolean algebra: AB + A'C" }).click();
  await expect(result).toContainText('Read as: (A ∧ B) ∨ (¬A ∧ C)', { timeout: 15000 });
  await expect(result).toContainText('Minterms: Σm(1, 3, 6, 7)');
  await page.getByRole('button', { name: 'Implication (tautology)' }).click();
  await expect(result).toContainText('Always true (a tautology).');
  await expect(result).toContainText('T T T | T');
  await page.getByRole('button', { name: 'Are two expressions equal?' }).click();
  await expect(result).toContainText('Always true (a tautology).');
  await expect(result).toContainText('0 0 |');
  // Wikipedia, "Canonical normal form": the sum bit is m1+m2+m4+m7
  await page.getByRole('button', { name: 'Sum bit of a full adder' }).click();
  await expect(result).toContainText('Minterms: Σm(1, 2, 4, 7)');
  await page.getByRole('button', { name: 'AND, OR, NOT' }).click();
  await expect(result).toContainText('A B C | A AND B | NOT C | (A AND B) OR NOT C');
});

test('truth-table-generator: errors say how to fix the input', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [expression, message] of [
    ['A XOR B OR C', '(A XOR B) OR C, or A XOR (B OR C)'],
    ["AB + A'C", 'For AND, write A*B. Or list the variables in "variables": A, B, C'],
    ['p v q', 'For OR write OR'],
    ['(A & B', 'An opening bracket "(" is not closed'],
    ['A & a', 'differ only in capital letters'],
    ['A & 😀', '"😀" is not expected'],
  ]) {
    await page.fill('#in-expression', expression);
    await expect(result).toContainText(message, { timeout: 15000 });
  }
  await page.fill('#in-expression', "AB + A'C");
  await page.fill('#in-variables', 'A, B, C');
  await expect(result).toContainText('Minterms: Σm(1, 3, 6, 7)');
});

test('truth-table-generator: size limits', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  const names = Array.from({ length: 11 }, (_, i) => `x${i + 1}`);
  await fillLarge(page, '#in-expression', names.slice(0, 10).join(' & '));
  await expect(result).toContainText('True in 1 of 1024 rows.', { timeout: 15000 });
  await fillLarge(page, '#in-expression', names.join(' & '));
  await expect(result).toContainText('There are 11 variables');
  await fillLarge(page, '#in-expression', 'A'.padEnd(1000));
  await expect(result).toContainText('True in 1 of 2 rows.');
  await fillLarge(page, '#in-expression', 'A'.padEnd(1001));
  await expect(result).toContainText('longer than 1000 characters');
});
