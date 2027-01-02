import { test, expect, fillLarge } from './fixtures';

const url = '/tools/betting-odds-parser/';
const out = '#tool-output';

// https://www.thespread.com/betting-tools/odds-converter/: +250 = 3.50 = 5/2 = 28.57%, and $100
// returns $350.
test('betting-odds-parser: exact result', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await expect(result).toHaveText('');
  await page.fill('#in-stake', '$100');
  await page.fill('#in-odds', '5/2');
  await expect(result).toContainText('Total return', { timeout: 15000 });
  expect(await result.textContent()).toBe(
    `5/2, read as fractional odds

Decimal:              3.50
Fractional:           5/2
American:             +250
Hong Kong:            2.50
Indonesian:           2.50
Malay:                -0.40
Implied probability:  28.57%

Stake:                $100.00
Profit if it wins:    $250.00
Total return:         $350.00`,
  );
});

// https://therundown.io/betting-calculators/no-vig-calculator: -150 / +130 has a vig of 3.48%
// and fair probabilities of 57.98% and 42.02%.
test('betting-odds-parser: deep link to a market', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams({ odds: 'Home: -150; Away: +130', mode: 'market' })}`);
  const result = page.locator(out);
  await expect(result).toContainText('an overround of 3.48%', { timeout: 15000 });
  await expect(result).toContainText(/Home: -150 +60\.00% +57\.98%/);
  await expect(result).toContainText(/Away: \+130 +43\.48% +42\.02%/);
  await expect(result).toContainText('proportional scaling');
  await expect(page.locator('.odds-table')).toHaveCount(2);
});

// https://www.sportsbookreview.com/picks/tools/odds-converter/: -125 = 1.80 = Hong Kong 0.80 =
// Indonesian -1.25 = Malay 0.80 = 55.56%.
test('betting-odds-parser: every form of plain numbers', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [form, odds] of [
    ['auto', '-125'],
    ['decimal', '1.80'],
    ['fractional', '0.8'],
    ['american', '-125'],
    ['hong_kong', '0.80'],
    ['indonesian', '-1.25'],
    ['malay', '0.80'],
  ]) {
    await page.fill('#in-odds', '');
    await page.selectOption('#in-odds_format', form);
    await expect(result).toHaveText('');
    await page.fill('#in-odds', odds);
    await expect(result).toContainText(/Decimal: +1\.80\n/, { timeout: 15000, useInnerText: true });
    await expect(result).toContainText('-125');
    await expect(result).toContainText('-1.25');
    await expect(result).toContainText('55.56%');
  }
  await page.selectOption('#in-odds_format', 'probability');
  await page.fill('#in-odds', '40');
  await expect(result).toContainText('40, read as a probability');
  await expect(result).toContainText('+150');
});

test('betting-odds-parser: unclear input', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-odds', '150');
  await expect(result).toContainText('"150" could be American or decimal odds. Write +150 (2.50 as decimal odds) or -150 (1.6667), or for decimal odds write 150.0 or choose Decimal.', { timeout: 15000 });
  await page.fill('#in-odds', '1.91');
  await expect(result).toContainText('91/100 (nearest usual fraction: 10/11, approximate, 1.9091 decimal)');
  await expect(result).toContainText('-109.8901 (rounded: -110, which is 52.38%)');
  await expect(result).toContainText('For Hong Kong odds (profit only), choose Hong Kong');
  await page.fill('#in-odds', '0.5');
  await expect(result).toContainText('Choose Hong Kong, Malay or Probability');
  await page.fill('#in-odds', '-50');
  await expect(result).toContainText('is not possible as American odds');
  await expect(result).toContainText('If it is Indonesian odds, choose Indonesian');
  await page.fill('#in-odds', '2.10');
  await page.selectOption('#in-mode', 'parlay');
  await expect(result).toContainText('a parlay needs at least 2 legs');
  await expect(result).toContainText('choose "Convert each value"');
  await expect(result).not.toContainText('odds_format');
});

// Python: 1/2.10 + 1/1.80 = 103.175%; without the margin 46.154% and 53.846%.
test('betting-odds-parser: names that end in a digit', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams({ odds: 'Team 1:2.10; Team 2:1.80', mode: 'market' })}`);
  const result = page.locator(out);
  await expect(result).toContainText('an overround of 3.17%', { timeout: 15000 });
  await expect(result).toContainText(/Team 1: 2\.10 +47\.62% +46\.15%/);
  await expect(result).toContainText(/Team 2: 1\.80 +55\.56% +53\.85%/);
  await page.fill('#in-odds', 'Team 1:2; Team 2:3');
  await expect(result).toContainText('Write "Team 1: 2.00" or "Team: 1/2"');
  await page.fill('#in-odds', '1/2.10');
  await expect(result).toContainText('one part of the fraction has a decimal point');
  await page.fill('#in-odds', '+250');
  await page.selectOption('#in-odds_format', 'hong_kong');
  await expect(result).toContainText('Choose American (3.50 as decimal odds)');
  await expect(result).not.toContainText('odds_format');
});

test('betting-odds-parser: limits', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await fillLarge(page, '#in-odds', Array(200).fill('-110').join('\n'));
  await expect(result).toContainText('200 odds converted.', { timeout: 15000 });
  await fillLarge(page, '#in-odds', Array(201).fill('-110').join('\n'));
  await expect(result).toContainText('there are more than 200 values');
  await fillLarge(page, '#in-odds', Array(51).fill('-110').join('\n'));
  await page.selectOption('#in-mode', 'market');
  await expect(result).toContainText('a market can have at most 50 outcomes, but there are 51 values');
});

test('betting-odds-parser: every example runs', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [label, text] of [
    ['Fractional odds 5/2', '350.00'],
    ['Mixed list', '6 odds converted.'],
    ['Two-way market at -110', 'add up to 104.76%'],
    ['Home, draw, away', 'an overround of 4.81%'],
    ['Parlay with 3 legs', '86.63'],
  ]) {
    await page.getByRole('button', { name: label, exact: true }).click();
    await expect(result).toContainText(text, { timeout: 15000 });
  }
});
