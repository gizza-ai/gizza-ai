import { test, expect } from './fixtures';

const url = '/tools/kelly-criterion/';
const out = '#tool-output';

// miniwebtool.com: -110 at 55% is 5.5%, half Kelly 2.75%, with an implied probability of 52.4%.
test('kelly-criterion: exact result for a bet', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await expect(page.locator('#in-odds_format')).toHaveValue('auto');
  await page.fill('#in-win_probability', '55%');
  await expect(result).toHaveText('');
  await page.fill('#in-odds', '-110');
  await expect(result).toContainText('Bet: 5.50% of your bankroll', { timeout: 15000 });
  await page.fill('#in-bankroll', '$1,000');
  await page.fill('#in-kelly_fraction', '1/2');
  await expect(result).toContainText('Amount: $27.50 of $1,000');
  expect(await result.textContent()).toBe(
    'Bet: 2.75% of your bankroll\nAmount: $27.50 of $1,000\n\n- Full Kelly: 5.50% ($55)\n- Half Kelly: 2.75% ($27.50), used here\n- Quarter Kelly: 1.38% ($13.75)\n- Chance of winning: 55%\n- Needed to break even: 52.38%\n- Odds: 1.9091 decimal, -110 American, 0.9091 to 1\n- Expected result: earns 5.00% of the bet on average\n- Expected growth: 0.10% of your bankroll per bet, compounded',
  );
});

// CFA Institute, Enterprising Investor (2018): 60% chance of +20%, else -20%, is 100%.
test('kelly-criterion: deep link for a trade', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams({ win_probability: '0.6', odds: '20%/20%', bankroll: '5000' })}`);
  const result = page.locator(out);
  await expect(result).toContainText('Position size: 100.00% of your capital\nAmount: 5,000 of 5,000', { timeout: 15000 });
  await expect(result).toContainText('Chance of winning: 60% (you entered 0.6)');
  await expect(result).toContainText('At risk: 20.00% of your capital (1,000)');
});

// topendsports.com: 45% at +150 (2.50) is 8.33%.
test('kelly-criterion: every odds format', async ({ page }) => {
  await page.goto(`${url}?win_probability=45%25&odds=2.5`);
  const result = page.locator(out);
  for (const [format, odds] of [['auto', '2.5'], ['decimal', '2.5'], ['american', '150'], ['fractional', '1.5'], ['price', '0.4'], ['price', '40'], ['auto', '+150'], ['auto', '3/2'], ['auto', '40¢'], ['auto', '2,5']]) {
    await page.fill('#in-odds', '');
    await expect(result).toHaveText('');
    await page.selectOption('#in-odds_format', format);
    await page.fill('#in-odds', odds);
    await expect(result).toContainText('Bet: 8.33% of your bankroll', { timeout: 15000 });
    await expect(result).toContainText('Odds: 2.50 decimal, +150 American, 1.5 to 1');
  }
  await page.selectOption('#in-odds_format', 'gain_loss');
  await page.fill('#in-odds', '20/10');
  await expect(result).toContainText('Position size: 175.00% of your capital');
});

test('kelly-criterion: two readings are refused or named', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams({ win_probability: '55%', odds: '2.5' })}`);
  const result = page.locator(out);
  await expect(result).toContainText('Bet: 25.00%', { timeout: 15000 });
  for (const [field, value, message] of [
    ['win_probability', '1', 'Your chance of winning: "1" could be 1% or 100%'],
    ['win_probability', '40%', 'No bet: 0% of your bankroll'],
    ['odds', '2', '2 was read as decimal odds'],
    ['odds', '150', 'or choose "Decimal" in the list'],
    ['odds', '0.4', 'choose "Contract price" in the list'],
    ['odds', '3:1', 'both directions'],
    ['odds', '6-4', 'such as 6/4'],
    ['odds', '20%/10', 'percent sign on one side only'],
    ['odds', '20/10', 'Odds: 3.00 decimal'],
    ['odds', '20%/10%', 'Position size: 325.00% of your capital'],
    ['bankroll', '1.500', 'could be 1500 or 1.500'],
    ['bankroll', '1,500', '1,500 was read as 1500'],
    ['kelly_fraction', '25', 'Write 25% for the first'],
    ['kelly_fraction', '25%', 'Bet: 6.25%'],
  ]) {
    const input = page.locator(`#in-${field}`);
    const before = await input.inputValue();
    await input.fill(value);
    await expect(result).toContainText(message);
    await expect(result).not.toContainText('_');
    await input.fill(before);
    await expect(result).toContainText('Bet: 25.00%');
  }
});

// The page prints a link and a command as examples; the link must work as it is.
test('kelly-criterion: the printed example link works', async ({ page }) => {
  await page.goto(url);
  const link = (await page.locator('pre').allTextContents()).find((t) => t.includes('/tools/kelly-criterion/?'));
  await page.goto(link!.slice(link!.indexOf('/tools/')).trim());
  await expect(page.locator(out)).toContainText('Bet: 2.75% of your bankroll\nAmount: $27.50 of $1,000', { timeout: 15000 });
});

test('kelly-criterion: example chips', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [label, text] of [
    ['55% at -110, half Kelly', 'Bet: 2.75% of your bankroll\nAmount: $27.50 of $1,000'],
    ['Contract at 40¢ you put at 45%', 'Bet: 2.08% of your bankroll\nAmount: $10.42 of $500'],
    ['Trade: +20% or -20%', 'Position size: 50.00% of your capital\nAmount: €5,000 of €10,000'],
  ]) {
    await page.getByRole('button', { name: label }).click();
    await expect(result).toContainText(text, { timeout: 15000 });
    await expect(result).not.toHaveClass(/error/);
  }
});
