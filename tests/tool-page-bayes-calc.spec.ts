import { test, expect, fillLarge } from './fixtures';

const url = '/tools/bayes-calc/';
const out = '#tool-output';

// yudkowsky.net/rational/bayes: 7.8% and 0.22%; of 10,000 women the groups are 80, 20, 950 and 8,950.
test('bayes-calc: exact result for the mammography problem', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await expect(result).toHaveText('');
  await page.fill('#in-prior', '1%');
  await page.fill('#in-sensitivity', '80%');
  await expect(result).toContainText('Specificity or false positive rate is missing', { timeout: 15000 });
  await page.fill('#in-false_positive_rate', '9.6%');
  await expect(result).toContainText('After a positive test');
  expect(await result.textContent()).toBe(
    'After a positive test: 7.764% (about 1 in 13)\nAfter a negative test: 0.223% (about 1 in 448)\n\nRead as: prior 1%, sensitivity 80%, specificity 90.4% (false positive rate 9.6%)\n\n10,000 people\n├─ 100 have the condition (1%)\n│  ├─ 80 test positive (80%)\n│  └─ 20 test negative (20%)\n└─ 9,900 do not (99%)\n   ├─ 950 test positive (9.6%)\n   └─ 8,950 test negative (90.4%)\n\nOf the 1,030 who test positive, 80 have the condition.\nOf the 8,970 who test negative, 20 have the condition.\n\nLikelihood ratio of a positive result: 8.333\nLikelihood ratio of a negative result: 0.2212',
  );
});

// Wikipedia, "Bayes' theorem", revision 1157496542: 45/235 = 19.15%.
test('bayes-calc: every way to write a probability', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams({ prior: '5%', sensitivity: '90%', specificity: '80%' })}`);
  const result = page.locator(out);
  await expect(result).toContainText('After a positive test: 19.15%', { timeout: 15000 });
  for (const prior of ['0.05', '1 in 20', '1/20', '50 per 1,000', 'odds 1:19', '19:1 against', '5,0%']) {
    await page.fill('#in-prior', '');
    await expect(result).toHaveClass(/error/);
    await page.fill('#in-prior', prior);
    await expect(result).toContainText('After a positive test: 19.15%');
    await expect(result).not.toHaveClass(/error/);
  }
  await page.fill('#in-sensitivity', '0.9');
  await page.fill('#in-specificity', '0.8');
  await expect(result).toContainText('After a positive test: 19.15%');
});

test('bayes-calc: unclear or impossible input is refused', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams({ prior: '5%', sensitivity: '90%', specificity: '80%' })}`);
  const result = page.locator(out);
  await expect(result).toContainText('19.15%', { timeout: 15000 });
  for (const [field, value, message] of [
    ['prior', '5', 'Prior: "5" has no percent sign. Write 5%'],
    ['prior', '1', 'can mean 1% or 100%'],
    ['prior', '1:4', 'Write "1 in 4" for 1 out of every 4, or "odds 1:4"'],
    ['prior', '1,234%', 'could be 1234 or 1.234'],
    ['prior', '1 in 1.000', 'could be 1000 or 1.000'],
    ['prior', '5-10%', 'looks like a range'],
    ['prior', '9'.repeat(101), 'At most 100 characters'],
    ['sensitivity', '120%', 'Sensitivity: "120%" is above 100%'],
    ['false_positive_rate', '80%', 'must add up to 100%'],
    ['results', '+/-', 'Write + or - for each result'],
  ]) {
    const before = await page.inputValue(`#in-${field}`);
    await page.fill(`#in-${field}`, value);
    await expect(result).toContainText(message);
    await expect(result).toHaveClass(/error/);
    await expect(result).not.toContainText('_');
    await page.fill(`#in-${field}`, before);
    await expect(result).toContainText('19.15%');
  }
});

// Exact fractions in Python: 41.2269% after two positive results.
test('bayes-calc: repeated tests and swapped values have a note', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams({ prior: '1%', sensitivity: '80%', false_positive_rate: '9.6%', results: '++' })}`);
  const result = page.locator(out);
  await expect(result).toContainText('After 2 positive and 0 negative: 41.23%', { timeout: 15000 });
  await expect(result).toContainText('as if they were independent');
  await page.fill('#in-results', '');
  await expect(result).not.toContainText('Notes');
  await page.fill('#in-false_positive_rate', '90.4%');
  await expect(result).toContainText('are not swapped');
});

// Wikipedia: 5/24 for machine C (revision 1157496542); 40% and a ratio of 2 give 57% ("Likelihood ratios in diagnostic testing").
test('bayes-calc: the form list shows the fields it needs', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await expect(page.locator('#in-sensitivity')).toBeVisible();
  await expect(page.locator('#in-hypotheses')).toBeHidden();
  await page.fill('#in-prior', '40%');
  await page.fill('#in-sensitivity', '90%');
  await page.selectOption('#bayes-form', 'odds');
  await expect(page.locator('#in-sensitivity')).toBeHidden();
  await page.fill('#in-likelihood_ratio', '2');
  await expect(result).toContainText('Posterior probability: 57.14%');
  await page.selectOption('#bayes-form', 'hypotheses');
  await expect(page.locator('#in-prior')).toBeHidden();
  await expect(result).toHaveText('');
  await page.fill('#in-hypotheses', 'A, 20%, 5%\nB, 30%, 3%\nC, 50%, 1%');
  await expect(result).toContainText('- C: 20.83%');
  await expect(result).toContainText('Probability of the evidence: 2.4%');
  // What was typed comes back.
  await page.selectOption('#bayes-form', 'test');
  await expect(page.locator('#in-sensitivity')).toHaveValue('90%');
  await expect(page.locator('#in-prior')).toHaveValue('40%');
});

test('bayes-calc: priors must add up unless the box is ticked', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams({ hypotheses: 'A, 40%, 5%\nB, 50%, 1%' })}`);
  const result = page.locator(out);
  await expect(page.locator('#bayes-form')).toHaveValue('hypotheses', { timeout: 15000 });
  await expect(result).toContainText('The priors add up to 90%, not 100%');
  await expect(result).toContainText('Or tick "Scale the priors"');
  await page.check('#in-normalize');
  // By hand: 40 x 5 against 50 x 1.
  await expect(result).toContainText('- A: 80%');
  await expect(result).toContainText('The priors added up to 90%');
  await fillLarge(page, '#in-hypotheses', 'x'.repeat(10001));
  await expect(result).toContainText('At most 10000 characters');
});

// The page prints a link as an example; it must work as it is.
test('bayes-calc: the printed example link works', async ({ page }) => {
  await page.goto(url);
  const link = (await page.locator('pre').allTextContents()).find((t) => t.includes('/tools/bayes-calc/?'));
  await page.goto(link!.slice(link!.indexOf('/tools/')).trim());
  await expect(page.locator(out)).toContainText('After 2 positive and 0 negative: 41.23%', { timeout: 15000 });
  await expect(page.locator(out)).not.toHaveClass(/error/);
  await expect(page.locator('#in-hypotheses')).toBeHidden();
});

test('bayes-calc: example chips and reset', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [label, text] of [
    ['Mammography problem', 'After a positive test: 7.764%'],
    ['Drug test', 'After a positive test: 19.15%'],
    ['Two positive tests', 'After 2 positive and 0 negative: 41.23%'],
    ['Likelihood ratio', 'Posterior probability: 57.14%'],
    ['Three machines', '- Machine C: 20.83%'],
  ]) {
    await page.getByRole('button', { name: label, exact: true }).click();
    await expect(result).toContainText(text, { timeout: 15000 });
    await expect(result).not.toHaveClass(/error/);
  }
  await page.click('#tool-reset');
  await expect(result).toHaveText('');
});
