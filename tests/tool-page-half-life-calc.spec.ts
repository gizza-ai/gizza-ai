import { test, expect } from './fixtures';

const url = '/tools/half-life-calc/';
const out = '#tool-output';

// OpenStax Chemistry 2e, section 21.3, check your learning (radon-222): 11.1 days.
test('half-life-calc: exact result', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-start_amount', '0.750 g');
  await page.fill('#in-remaining_amount', '0.100 g');
  await page.fill('#in-half_life', '3.823 days');
  await expect(page.locator(out)).toContainText('Elapsed time: 11.113 days', { timeout: 15000 });
  expect(await page.locator(out).textContent()).toBe(
    [
      'Elapsed time: 11.113 days',
      '',
      'Start amount: 0.75 g',
      'Remaining amount: 0.1 g',
      'Decayed amount: 0.65 g',
      'Remaining: 13.3333%',
      'Decayed: 86.6667%',
      'Half-life: 3.823 days',
      'Number of half-lives: 2.90689',
      'Decay constant (ln 2 ÷ half-life): 0.18131 per day (2.09849e-6 per second)',
      'Mean lifetime (half-life ÷ ln 2): 5.51542 days',
      '',
      'Calculation: elapsed time = half-life × log2(start amount ÷ remaining amount) = 3.823 days × log2(0.75 g ÷ 0.1 g) = 3.823 days × 2.90689 = 11.113 days',
    ].join('\n'),
  );
});

// OpenStax Chemistry 2e, example 21.6 (Dead Sea Scrolls): 1910 years, rounded.
test('half-life-calc: deep link', async ({ page }) => {
  const query = new URLSearchParams({ start_amount: '13.6 dpm/g', remaining_amount: '10.8 dpm/g', elapsed_time: 'solve', half_life: '5730 years' });
  await page.goto(`${url}?${query}`);
  await expect(page.locator(out)).toContainText('Elapsed time: 1905.66 years', { timeout: 15000 });
  await expect(page.locator(out)).toContainText('A year was counted as 365.25 days');
});

test('half-life-calc: the examples for the CLI and the link work', async ({ page }) => {
  await page.goto(url);
  await expect(page.locator('.tool-cli-code').first()).toHaveText("gizza tool half-life-calc \"80 mg\" 'remaining_amount=solve' 'elapsed_time=24 h' 'half_life=8 h'");
  const link = (await page.locator('.tool-cli-code').filter({ hasText: /\/tools\/.*\?/ }).textContent()) ?? '';
  await page.goto(link.trim().slice(link.trim().indexOf('/tools/')));
  await expect(page.locator(out)).toContainText('Remaining amount: 10 mg', { timeout: 15000 });
});

test('half-life-calc: example chips replace each other', async ({ page }) => {
  await page.goto(url);
  for (const [name, text, second] of [
    ['80 mg after 24 hours', 'Remaining amount: 10 mg', 'Decayed: 87.5%'],
    // calculator.net prints 11,460 years for this case.
    ['Carbon-14: 25% left', 'Elapsed time: 11460 years', '25% was read as the share that remains'],
    // Omni Calculator prints 19.88 minutes for this case.
    ['Find the half-life', 'Half-life: 19.8777 min', 'Remaining: 84%'],
    ['Find the start amount', 'Start amount: 160 mg', 'Elapsed time: 1 day (24 h)'],
    ['Percent left after 5 half-lives', 'Remaining amount: 3.125%', 'Decayed: 96.875%'],
    // OpenStax Chemistry 2e, example 21.5: 0.132 per year.
    ['Half-life to decay constant', 'Decay constant (ln 2 ÷ half-life): 0.131527 per year', '7.603 years'],
  ]) {
    await page.getByRole('button', { name, exact: true }).click();
    await expect(page.locator(out)).toContainText(text, { timeout: 15000 });
    await expect(page.locator(out)).toContainText(second);
  }
});

test('half-life-calc: a half-filled form gets a hint, a full one an error', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-start_amount', '80 mg');
  await page.fill('#in-elapsed_time', '24 h');
  await expect(result).toHaveText('One more value is needed: the half-life or the remaining amount.', { timeout: 15000 });
  await expect(result).not.toHaveClass(/error/);
  await page.fill('#in-half_life', '8 h');
  await expect(result).toContainText('Remaining amount: 10 mg');
  await page.fill('#in-remaining_amount', '20 mg');
  await expect(result).toContainText('They do not fit together');
  await expect(result).toHaveClass(/error/);
});

test('half-life-calc: two readings are refused or named', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [start, rest, elapsed, halfLife, text] of [
    ['80 mg', '', '5 m', '2 h', 'minutes or months'],
    ['80 mg', '25', '', '2 h', 'Write 25 mg or 25%'],
    ['80 mg', '75% decayed', '', '2 h', 'Elapsed time: 4 h'],
    ['80 mg', '60 mg decayed', '', '2 h', 'Enter what is left'],
    ['80 mg', '', '5,730 years', '5730 years', '5,730 was read as 5730'],
    ['12,5 g', '3,125 g', '', '2 h', 'unclear if 3,125'],
    ['80 mg', '', '5 h', '5% per year', 'such as 95%'],
    ['80 mg', '', '1:30', '2 h', '1 h 30 min'],
    ['10 g', '20 g', '', '2 h', 'not swapped'],
    ['10 g', '0 g', '', '2 h', 'never reaches exactly 0'],
    ['-10 g', '', '1 h', '2 h', 'cannot be negative'],
    ['100 mg', '', '1 year', '1 h', 'Remaining amount: less than 1e-300 mg'],
    ['80 mg', '', '15 é', '2 h', 'is not a time'],
    ['9'.repeat(101), '', '1 h', '2 h', 'at most 100 characters'],
  ]) {
    await page.fill('#in-start_amount', start);
    await page.fill('#in-remaining_amount', rest);
    await page.fill('#in-elapsed_time', elapsed);
    await page.fill('#in-half_life', halfLife);
    await expect(result).toContainText(text, { timeout: 15000 });
  }
});

// In capitals, mg would read MG and Bq BQ.
test('half-life-calc: labels keep the case of the units', async ({ page }) => {
  await page.goto(url);
  for (const name of ['start_amount', 'remaining_amount', 'elapsed_time', 'half_life']) {
    await expect(page.locator(`label[for="in-${name}"]`)).toHaveCSS('text-transform', 'none');
  }
});
