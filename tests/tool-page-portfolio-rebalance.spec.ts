import { test, expect, fillLarge } from './fixtures';

const url = '/tools/portfolio-rebalance/';
const out = '#tool-output';

// calculator.academy publishes this case: $52,000 / $22,000 / $6,000 at 60/30/10 is
// sell $4,000, buy $2,000, buy $2,000.
test('portfolio-rebalance: exact result', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await expect(page.locator('#in-method')).toHaveValue('buy_and_sell');
  await expect(page.locator('#in-whole_shares')).not.toBeChecked();
  await page.fill('#in-holdings', 'Stocks, $52,000\nBonds, $22,000\nGold, $6,000');
  await expect(result).toHaveText('');
  await page.fill('#in-targets', 'Stocks 60%\nBonds 30%\nGold 10%');
  await expect(result).toContainText('Sell $4,000.00 of Stocks', { timeout: 15000 });
  expect(await result.textContent()).toBe(
    'Sell $4,000.00 of Stocks\nBuy $2,000.00 of Bonds\nBuy $2,000.00 of Gold\n\nTotal: $80,000.00\n\n' +
      'Holding        Now   Now %  Target %      Trade      After  After %\n' +
      'Stocks   52,000.00  65.00%    60.00%  -4,000.00  48,000.00   60.00%\n' +
      'Bonds    22,000.00  27.50%    30.00%  +2,000.00  24,000.00   30.00%\n' +
      'Gold      6,000.00   7.50%    10.00%  +2,000.00   8,000.00   10.00%',
  );
  await expect(page.locator(`${out} .pr-table`)).toBeVisible();
});

// flaviocopes.com publishes this case: 26 VXUS, 1 VTI, 1 BNDX and $1.30 left over.
test('portfolio-rebalance: deep link, new money in whole shares', async ({ page }) => {
  const query = {
    holdings: 'VTI Brokerage, 85 @ $289.40\nVXUS, 210 @ $63.85\nQQQ, $6,147.60\nVTI Roth, 40 @ $289.40\nBND, $12,978.00\nBNDX, 60 @ $49.20',
    targets: '35/25/0/20/15/5',
    cash_flow: '2000',
    method: 'cash_flow_only',
    whole_shares: 'true',
  };
  await page.goto(`${url}?${new URLSearchParams(query)}`);
  const result = page.locator(out);
  await expect(result).toContainText('Buy $1,660.10 of VXUS (26 shares at 63.85)', { timeout: 15000 });
  await expect(result).toContainText('Buy $289.40 of VTI Roth (1 share at 289.40)');
  await expect(result).toContainText('Buy $49.20 of BNDX (1 share at 49.20)');
  await expect(result).toContainText('$1.30 is left over');
  await expect(result).toContainText('Total: $71,661.10 + $2,000.00 added = $73,661.10');
  await page.uncheck('#in-whole_shares');
  await expect(result).not.toContainText('left over');
  await page.selectOption('#in-method', 'buy_and_sell');
  // The same page: VXUS is $5,006.78 short.
  await expect(result).toContainText('Buy $5,006.78 of VXUS');
  await expect(result).toContainText('Sell $6,147.60 of QQQ');
});

// By hand: the total is 2,800 and the goal of A 1,680. It is 120 above; one share less is 480 below.
test('portfolio-rebalance: whole shares never move a holding away from its target', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams({ holdings: 'A, 3 @ 600\nB, 100 @ 10', targets: 'A 60%, B 40%', whole_shares: 'true' })}`);
  const result = page.locator(out);
  await expect(result).toContainText('No trades: a trade in whole shares would bring no holding closer', { timeout: 15000 });
  await expect(result).toContainText('more than 1 percentage point from their target: "A", "B"');
  await expect(result).not.toContainText('left over');
});

test('portfolio-rebalance: every example button gives a result', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [label, text] of [
    ['60/30/10', 'Sell $10,000.00 of Stocks\nBuy $10,000.00 of Bonds'],
    ['New money, no selling', 'Buy $2,000.00 of Bonds\nBuy $2,000.00 of Gold'],
    // By hand: 111 VTI are 95.50 above the goal of 27,710, 110 are 155 below, so 9 are sold. With 119 VXUS,
    // 2,229 of cash and the 2,000 there is 13,766.30 for BND: 190 shares; 191 cost 13,771.10.
    ['Funds in whole shares', 'Sell $2,254.50 of VTI (9 shares at 250.50)\nSell $7,282.80 of VXUS (119 shares at 61.20)\nTake $2,229.00 from Cash\nBuy $13,699.00 of BND (190 shares at 72.10)\n$67.30 is left over'],
  ]) {
    await page.getByRole('button', { name: label, exact: true }).click();
    await expect(result).toContainText(text, { timeout: 15000 });
  }
});

test('portfolio-rebalance: two readings are refused or named', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams({ holdings: 'Stocks, 700\nBonds, 300', targets: '60/40' })}`);
  const result = page.locator(out);
  await expect(result).toContainText('Sell 100.00 of Stocks', { timeout: 15000 });
  await expect(result).toContainText('in the order of the holdings');
  for (const [field, value, message] of [
    ['holdings', 'Stocks, 1.500\nBonds, 300', 'Holdings, line 1: the amount for "Stocks" ("1.500") could be 1500 or 1.500. Write 1500 or 1.5.'],
    ['holdings', 'Stocks, 1,500\nBonds, 300', '"1,500" was read as 1500.'],
    ['holdings', 'Stocks, 700, 60\nBonds, 300, 40', 'For a target write 60%'],
    ['holdings', 'S&P 500,100\nBonds, 300', 'can be read in two ways'],
    ['holdings', 'Stocks, $700\nBonds, €300', 'more than one currency ($ and €)'],
    ['targets', 'Stocks 33,3%, Bonds 66,7%', 'Use a point for decimals'],
    ['targets', 'Stocks 0.6, Bonds 0.4', 'read as fractions: 0.6 is 60%'],
    ['targets', 'Stock 60%, Bonds 40%', 'Target allocation: no target for "Stocks"'],
    ['targets', 'Stocks 60%, Bonds 30%', '90%, not 100% (10 points missing)'],
    ['cash_flow', '-1000', 'Money to add or withdraw: you cannot withdraw 1,000.00'],
    ['targets', 'Stocks 1, Bonds 0', 'read as fractions: 1 is 100%'],
    ['cash_flow', '1,5', '"1,5" was read as 1.5, with a decimal comma.'],
    ['holdings', 'Name, Value\nStocks, 700\nBonds, 300', '"Name, Value", was read as column names'],
    ['holdings', 'Stocks, 70.000,00\nBonds, 30.000,00', 'for a decimal comma put a semicolon after the name'],
    ['holdings', 'Stocks; 70.000,00\nBonds; 30.000,00', 'Total: 100,000.00'],
    ['holdings', 'Stocks, 100 JPY\nBonds, 101.5 JPY', '"101.5" was rounded to 102'],
    ['cash_flow', '1.500', 'Money to add or withdraw: "1.500" could be 1500'],
  ]) {
    const input = page.locator(`#in-${field}`);
    const before = await input.inputValue();
    await input.fill(value);
    await expect(result).toContainText(message);
    await input.fill(before);
    await expect(result).toContainText('Sell 100.00 of Stocks');
  }
  await page.selectOption('#in-method', 'cash_flow_only');
  await expect(result).toContainText('enter the amount you add (5000) or withdraw (-2000); or choose "Buy and sell" in the list');
});

test('portfolio-rebalance: 200 holdings work, 201 do not', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  const rows = (n: number) => Array.from({ length: n }, (_, i) => `H${i}, ${i ? 5 : 1005}, ${i ? 0.5 : 0.5}%`).join('\n');
  await fillLarge(page, '#in-holdings', rows(200));
  // 200 x 0.5% of 2,000 is 10 each.
  await expect(result).toContainText('Sell 995.00 of H0\nBuy 5.00 of H1\n', { timeout: 15000 });
  await fillLarge(page, '#in-holdings', rows(201));
  await expect(result).toContainText('At most 200 holdings are possible');
});

test('portfolio-rebalance: the table scrolls inside its box on a phone', async ({ page }) => {
  await page.setViewportSize({ width: 375, height: 800 });
  await page.goto(`${url}?${new URLSearchParams({ holdings: 'Stocks, 70000\nBonds, 30000', targets: '60/40' })}`);
  const table = page.locator(`${out} .pr-table`);
  await expect(table).toContainText('Stocks   70,000.00  70.00%    60.00%  -10,000.00', { timeout: 15000 });
  expect(await table.evaluate((el) => el.scrollWidth > el.clientWidth)).toBe(true);
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
});
