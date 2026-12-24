import { test, expect } from './fixtures';

const url = '/tools/one-rep-max/';
const out = '#tool-output';

// ajdesigner.com/one-rep-max, worked example and percentage table: 100 kg × 5 is 112.5 kg
// (Brzycki), 116.7 kg (Epley), 117.5 kg (Lombardi) and 112.5 kg (O'Conner).
// Mayhew, Wathen, Lander and the rep maxes: Python 3 `decimal`.
test('one-rep-max: exact result', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-weight', '100 kg');
  await expect(page.locator(out)).toHaveText('');
  await page.fill('#in-reps', '5');
  await page.selectOption('#in-formula', 'brzycki');
  await expect(page.locator(out)).toContainText('112.5 kg (248 lb)', { timeout: 15000 });
  expect(await page.locator(out).textContent()).toBe(
    [
      'Estimated one-rep max: 112.5 kg (248 lb), from 100 kg for 5 reps with the Brzycki formula.',
      '',
      '100 kg × 36 ÷ (37 − 5) = 112.5 kg',
      '',
      '% of max      kg   ~reps',
      '    100%   112.5       1',
      '     95%   106.9       3',
      '     90%   101.3       5',
      '     85%    95.6       6',
      '     80%    90.0       8',
      '     75%    84.4      10',
      '     70%    78.8      12',
      '     65%    73.1      14',
      '     60%    67.5      15',
      '     55%    61.9      17',
      '     50%    56.3      19',
      '',
      'Max for       kg   % max',
      '  1 rep    112.5  100.0%',
      '  2 reps   109.4   97.2%',
      '  3 reps   106.3   94.4%',
      '  4 reps   103.1   91.7%',
      '  5 reps   100.0   88.9%',
      '  6 reps    96.9   86.1%',
      '  7 reps    93.8   83.3%',
      '  8 reps    90.6   80.6%',
      '  9 reps    87.5   77.8%',
      ' 10 reps    84.4   75.0%',
      ' 11 reps    81.3   72.2%',
      ' 12 reps    78.1   69.4%',
      '',
      'Formula       kg',
      'Epley      116.7',
      'Brzycki    112.5',
      'Lombardi   117.5',
      'Mayhew     119.0',
      "O'Conner   112.5",
      'Wathen     116.6',
      'Lander     113.7',
    ].join('\n'),
  );
});

// Wikipedia, "One-repetition maximum": 100 lb for 10 reps is 133 lb.
test('one-rep-max: deep link', async ({ page }) => {
  const query = new URLSearchParams({ weight: '100 lb', reps: '10', round_to: '5', percentages: '75, 62.5' });
  await page.goto(`${url}?${query}`);
  await expect(page.locator(out)).toContainText('133.3 lb', { timeout: 15000 });
  const text = (await page.locator(out).textContent()) ?? '';
  expect(text).toContain('% of max      lb    to 5   ~reps\n     75%   100.0     100      10\n   62.5%    83.3      85      18\n\n');
});

test('one-rep-max: the examples for the CLI and the link work', async ({ page }) => {
  await page.goto(url);
  await expect(page.locator('.tool-cli-code').first()).toContainText('gizza tool one-rep-max');
  const link = (await page.locator('.tool-cli-code').filter({ hasText: /\/tools\/.*\?/ }).textContent()) ?? '';
  await page.goto(link.trim().slice(link.trim().indexOf('/tools/')));
  await expect(page.locator(out)).toContainText('116.7 kg', { timeout: 15000 });
});

// Python 3 `decimal` with the equations of Mayhew et al. 2008, table 2.
test('one-rep-max: every formula', async ({ page }) => {
  await page.goto(`${url}?weight=225+lb&reps=8`);
  for (const [formula, max] of [
    ['epley', '285'],
    ['brzycki', '279.3'],
    ['lombardi', '277'],
    ['mayhew', '284.1'],
    ['oconner', '270'],
    ['wathen', '287.3'],
    ['lander', '281.5'],
  ]) {
    await page.selectOption('#in-formula', formula);
    await expect(page.locator(out)).toContainText(`max: ${max} lb`, { timeout: 15000 });
  }
});

test('one-rep-max: example chips replace each other', async ({ page }) => {
  await page.goto(url);
  for (const [name, text, missing] of [
    ['225 lb for 8, Brzycki, 5 lb steps', 'max: 279.3 lb', '65, 75'],
    ['Table for a known max of 140 kg', 'One-rep max: 140 kg (308.6 lb), as lifted.', 'Formula '],
    ['Only 65%, 75% and 85%', 'max: 96 kg', ' 80%'],
    ['100 kg for 5 reps', 'max: 116.7 kg', 'to 2.5'],
  ]) {
    await page.getByRole('button', { name, exact: true }).click();
    await expect(page.locator(out)).toContainText(text, { timeout: 15000 });
    await expect(page.locator(out)).not.toContainText(missing);
  }
});

test('one-rep-max: two readings are refused or named', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-reps', '5');
  for (const [weight, text] of [
    ['1,500 lb', 'could be 1500 or 1.500'],
    ['1.500 kg', 'could be 1500 or 1.500'],
    ['100 kg x 5', 'Enter only the weight here'],
    ['+20 kg', 'body weight'],
    ['2 plates', 'total weight with the bar'],
    ['16 st', 'stone'],
    ['é', 'is not a weight'],
    ['0 kg', 'outside the range of 0.5 to 5000'],
    ['5001 kg', 'outside the range'],
    ['9'.repeat(201), 'at most 200 characters'],
  ]) {
    await page.fill('#in-weight', weight);
    await expect(result).toHaveClass(/error/, { timeout: 15000 });
    await expect(result).toContainText(text);
  }
  for (const [weight, text] of [
    ['102,5 kg', '102,5 was read as 102.5'],
    ['100', 'The weight has no unit'],
    ['5000 kg', 'max: 5833.3 kg'],
  ]) {
    await page.fill('#in-weight', weight);
    await expect(result).toContainText(text);
  }
  await page.fill('#in-weight', '100 kg');
  for (const [reps, text] of [
    ['5.5', 'not a whole number'],
    ['0', '0 reps'],
    ['31', 'too many'],
    ['30', 'unreliable'],
    ['10', 'max: 133.3 kg'],
  ]) {
    await page.fill('#in-reps', reps);
    await expect(result).toContainText(text);
  }
  for (const [percentages, text] of [
    ['0.65', '0.65 could be 65% or 0.65%'],
    ['62,5', 'write 62.5 and not 62,5'],
    ['82,50', 'two percentages'],
    ['50-100', 'range'],
    ['105', '140.0       -'],
  ]) {
    await page.fill('#in-percentages', percentages);
    await expect.poll(async () => await result.textContent(), { timeout: 15000 }).toContain(text);
  }
  await page.fill('#in-round_to', '51');
  await expect(result).toContainText('outside the range of 0.1 to 50');
});

test('one-rep-max: fits a phone', async ({ page }) => {
  await page.setViewportSize({ width: 360, height: 800 });
  try {
    await page.goto(`${url}?weight=100+kg&reps=5&round_to=2.5`);
    await expect(page.locator('.orm-table')).toContainText('to 2.5', { timeout: 15000 });
    // All columns are visible.
    expect(await page.locator('.orm-table').evaluate((e) => e.scrollWidth - e.clientWidth)).toBeLessThanOrEqual(0);
    expect(await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth)).toBeLessThanOrEqual(0);
    await expect(page.locator('label[for="in-weight"]')).toHaveCSS('text-transform', 'none');
  } finally {
    await page.setViewportSize({ width: 1280, height: 720 });
  }
});
