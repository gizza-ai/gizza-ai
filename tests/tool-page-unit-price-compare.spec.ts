import { test, expect, fillLarge } from './fixtures';

const url = '/tools/unit-price-compare/';
const out = '#tool-output';

// Expected values: Python 3 fractions.Fraction with the factors of NIST Handbook 44, Appendix C.
test('unit-price-compare: exact text', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-offers', '500 g for 2.49\n750 g for 3.29');
  const result = page.locator(out);
  await expect(result.locator('.price-table')).toHaveCount(1, { timeout: 15000 });
  expect(await result.textContent()).toBe(
    [
      'Best price: 750 g for 3.29, 0.4387 per 100 g.',
      'That is 11.9% cheaper than 500 g for 2.49, 0.498 per 100 g.',
      '',
      'Rank  Offer           Per 100 g  Best is cheaper by',
      '1     750 g for 3.29  0.4387     best',
      '2     500 g for 2.49  0.498      11.9%',
    ].join('\n'),
  );
});

test('unit-price-compare: deep link with every parameter', async ({ page }) => {
  const offers = encodeURIComponent('12 oz for $3.99; 1 lb for $4.99; 12 US fl oz for $1.50; 1 L for $2');
  await page.goto(`${url}?offers=${offers}&weight_per=lb&volume_per=100ml`);
  const result = page.locator(out);
  await expect(result).toContainText('1 lb for $4.99, $4.99 per lb.', { timeout: 15000 });
  await expect(result).toContainText('12 oz for $3.99, $5.32 per lb.');
  await expect(result).toContainText('Best price by volume: 1 L for $2.00, $0.20 per 100 ml.');
  await expect(result).toContainText('12 US fl oz for $1.50, $0.4227 per 100 ml.');
  await expect(result).toContainText('ranked separately');
  await expect(page.locator('#in-weight_per')).toHaveValue('lb');
  await expect(page.locator('#in-volume_per')).toHaveValue('100ml');
});

test('unit-price-compare: example chips', async ({ page }) => {
  await page.goto(url);
  for (const [name, text] of [
    ['500 g or 750 g', 'Best price: 750 g for 3.29, 0.4387 per 100 g.'],
    ['12 oz or 1 lb', 'Best price: 1 lb for $4.99, $0.3119 per oz.'],
    ['Cans or a bottle', 'That is 38.4% cheaper than Cans: 6 × 330 ml for 4.50, 2.2727 per litre.'],
  ]) {
    await page.getByRole('button', { name, exact: true }).click();
    await expect(page.locator(out)).toContainText(text, { timeout: 15000 });
  }
});

test('unit-price-compare: an error names the offer and can be corrected', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-offers', '6 x 330 ml @ 0.75\n2 L for 2.80');
  const result = page.locator(out);
  await expect(result).toContainText('Offer 1 ("6 x 330 ml @ 0.75")', { timeout: 15000 });
  await expect(result).toHaveClass(/error/);
  await page.fill('#in-offers', '6 x 330 ml, 0.75 each\n2 L for 2.80');
  await expect(result).toContainText('Best price: 2 L for 2.80, 1.40 per litre.');
  await expect(result).not.toHaveClass(/error/);
});

test('unit-price-compare: names are shown as text', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-offers', 'Café & Crème: 500 g for 2\n[b]: 1 kg for 5');
  await expect(page.locator(out)).toContainText('Best price: Café & Crème: 500 g for 2.00, 0.40 per 100 g.', { timeout: 15000 });
});

test('unit-price-compare: too long a list is refused', async ({ page }) => {
  await page.goto(url);
  await fillLarge(page, '#in-offers', '500 g for 2.49\n'.repeat(5000));
  await expect(page.locator(out)).toContainText('longer than 5000 characters', { timeout: 15000 });
});
