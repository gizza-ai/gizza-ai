import { test, expect } from './fixtures';

const url = '/tools/black-scholes/';
const out = '#tool-output';
const link = (params: Record<string, string>) => `${url}?${new URLSearchParams(params)}`;
const hull = { spot: '42', strike: '40', time: '6', time_unit: 'months', rate: '10', volatility: '20' };

// Hull, Options, Futures and Other Derivatives: call 4.76, put 0.81. Greeks from QuantLib 1.44.1.
test('black-scholes: exact result', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.selectOption('#in-time_unit', 'months');
  await page.fill('#in-time', '6');
  await page.fill('#in-rate', '10');
  await page.fill('#in-volatility', '20');
  await page.fill('#in-spot', '42');
  await expect(result).toHaveText('');
  await page.fill('#in-strike', '40');
  await expect(result).toContainText('European call at 20% volatility: 4.7594.', { timeout: 15000 });
  const text = await result.textContent();
  for (const row of [
    'Price per share            4.7594     0.8086',
    'Delta                      0.7791    -0.2209',
    'Gamma                     0.04996    0.04996',
    'Vega per 1% point         0.08813    0.08813',
    'Theta per calendar day   -0.01249  -0.002066',
    'Rho per 1% point           0.1398   -0.05043',
  ]) {
    expect(text).toContain(`\n${row}\n`);
  }
  await expect(result).toContainText('an American option can be worth more');
});

// Hull: 21, 20, 10%, 3 months, call at 1.875: 23.5% a year. mpmath: 23.451291.
test('black-scholes: deep link to an implied volatility', async ({ page }) => {
  await page.goto(link({ spot: '21', strike: '20', time: '0.25', time_unit: 'years', rate: '10', market_price: '1.875', option_type: 'call' }));
  const result = page.locator(out);
  await expect(result).toContainText('Implied volatility of the call at a market price of 1.875: 23.4513% per year.', { timeout: 15000 });
  await page.fill('#in-market_price', '0.9');
  await expect(result).toContainText('too low');
  await expect(result).toHaveClass(/error/);
  // QuantLib: a put at 2.448146934 has a volatility of 20%.
  await page.goto(link({ spot: '49', strike: '50', time: '0.3846 years', rate: '5', market_price: '2.448146934', option_type: 'put' }));
  await expect(result).toContainText('Implied volatility of the put at a market price of 2.448146934: 20% per year.', { timeout: 15000 });
});

// Hull's example for the Greeks: theta -4.31 a year, -0.0118 per calendar and -0.0171 per trading day.
test('black-scholes: day count and units of time', async ({ page }) => {
  await page.goto(link({ spot: '49', strike: '50', time: '0.3846', time_unit: 'years', rate: '5', volatility: '20' }));
  const result = page.locator(out);
  await expect(result).toContainText(/Theta per calendar day +-0\.0118/, { timeout: 15000 });
  await page.selectOption('#in-day_count', 'trading_252');
  await expect(result).toContainText(/Theta per trading day +-0\.01708/);
  await expect(result).toContainText(/Theta per year +-4\.305/);
  await page.fill('#in-time', '63');
  for (const [unit, text] of [['days', '63 trading days = 0.25 years'], ['weeks', '63 weeks = 1.208219 years'], ['months', '63 months = 5.25 years'], ['years', 'time 63 years']]) {
    await page.selectOption('#in-time_unit', unit);
    await expect(result).toContainText(text);
  }
  await page.selectOption('#in-day_count', 'calendar_365');
  await page.selectOption('#in-time_unit', 'days');
  await expect(result).toContainText('63 calendar days = 0.172603 years');
});

test('black-scholes: two readings are refused or named', async ({ page }) => {
  await page.goto(link({ ...hull, spot: '1,500', strike: '1500' }));
  const result = page.locator(out);
  await expect(result).toContainText('Asset price: 1,500 was read as 1500, with a thousands comma', { timeout: 15000 });
  for (const [field, value, message] of [
    ['strike', '99,50', 'Asset price: "1,500" could be 1500 or 1.500'],
    ['volatility', '0.2', 'Volatility: "0.2" could be 0.2% or 20%'],
    ['volatility', '1.5', '1.5% or 150%'],
    ['rate', '0.05', 'Interest rate: "0.05" could be 0.05% or 5%'],
    ['time', '2027-03-19', 'is a date or a calculation'],
    ['rate', '', 'Missing: Interest rate (0 to ignore interest)'],
  ]) {
    const input = page.locator(`#in-${field}`);
    const before = await input.inputValue();
    await input.fill(value);
    await expect(result).toContainText(message);
    await expect(result).toHaveClass(/error/);
    await input.fill(before);
    await expect(result).toContainText('European call at 20%');
  }
  await page.selectOption('#in-time_unit', 'days');
  await page.fill('#in-time', '0.5');
  await expect(result).toContainText('less than one day');
  await page.fill('#in-time', '0.5 years');
  await expect(result).toContainText('not "Time is in"');
});

test('black-scholes: expiry now, no volatility, limits', async ({ page }) => {
  await page.goto(link({ ...hull, time: '0' }));
  const result = page.locator(out);
  await expect(result).toContainText('The option expires now', { timeout: 15000 });
  await expect(result).toContainText(/Price per share +2\.0000 +0\n/);
  await page.fill('#in-time', '6');
  // 42 - 40 e^(-0.05) = 3.9508
  await page.fill('#in-volatility', '0');
  await expect(result).toContainText('European call at 0% volatility: 3.9508.');
  await page.fill('#in-volatility', '1000');
  await expect(result).toContainText('European call at 1,000% volatility');
  await page.fill('#in-volatility', '1000.1');
  await expect(result).toContainText('Volatility must be from 0% to 1000%');
});

test('black-scholes: example chips give the results on the page', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [label, text] of [
    ['Price a call and a put', 'European put at 20% volatility: 0.8086.'],
    ['Implied volatility', '23.4513% per year'],
    ['Index option with dividends', 'European call at 20% volatility: 51.8330.'],
  ]) {
    await page.getByRole('button', { name: label }).click();
    await expect(result).toContainText(text, { timeout: 15000 });
    await expect(result).not.toHaveClass(/error/);
  }
});

// The sample link that the page itself shows.
test('black-scholes: documented link works', async ({ page }) => {
  await page.goto(`${url}?spot=42&strike=40&time=30%20days&time_unit=days&rate=5&volatility=20&market_price=2.50&option_type=call&dividend_yield=0&day_count=calendar_365`);
  const result = page.locator(out);
  await expect(result).toContainText('European call at 20% volatility: 2.3899.', { timeout: 15000 });
  await expect(result).toContainText('Implied volatility of the call at a market price of 2.5:');
  await expect(result).not.toHaveClass(/error/);
});
