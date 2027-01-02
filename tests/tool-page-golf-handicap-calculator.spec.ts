import { test, expect } from './fixtures';

const url = '/tools/golf-handicap-calculator/';
const out = '#tool-output';

// By hand, Rule 5.1: 113/131 × 13.8 = 11.90; 113/125 × −2.3 = −2.08; 113/120 × 24.2 = 22.79. Rule 5.2a: lowest − 2.0.
test('golf-handicap-calculator: three rounds with a plus handicap', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-rounds', '85 71.2 131\n70 72.3 125\n95 69.8 120 1');
  await expect(page.locator('#tool-output .golf-answer')).toHaveText('Handicap Index: +4.1', { timeout: 15000 });
  const text = (await page.locator(out).textContent()) ?? '';
  expect(text.trim().split('\n').slice(0, 12)).toEqual([
    'Handicap Index: +4.1',
    'The lowest of 3 differentials, minus 2.0',
    '',
    'Score differentials (* = counts)',
    '  1.  11.9    (113 ÷ 131) × (85 − 71.2) ≈ 11.9038',
    '  2.  −2.1 *  (113 ÷ 125) × (70 − 72.3) = −2.0792',
    '  3.  22.8    (113 ÷ 120) × (95 − 69.8 − 1) ≈ 22.7883',
    '',
    'Steps',
    '- Lowest differential: −2.1',
    '- Adjustment for few rounds: −2.1 − 2.0 = −4.1',
    '- Nearest tenth: −4.1',
  ]);
});

// (9.8 + 11.9) ÷ 2 − 1.0 = 9.85, upwards to 9.9
test('golf-handicap-calculator: link with ready differentials', async ({ page }) => {
  await page.goto(`${url}?differentials=11.9%2C%2014.2%2C%209.8%2C%2016.5%2C%2012.3%2C%2018.0`);
  await expect(page.locator(out)).toContainText('Handicap Index: 9.9', { timeout: 15000 });
  await expect(page.locator(out)).toContainText('Adjustment for few rounds: 10.85 − 1.0 = 9.85');
});

test('golf-handicap-calculator: swapped values, and more than 20 rounds', async ({ page }) => {
  await page.goto(url);
  const body = page.locator('body');
  await page.fill('#in-rounds', '85 131 71.2');
  await expect(body).toContainText('in this order: 85 71.2 131', { timeout: 15000 });
  // A table with its own order
  await page.fill('#in-rounds', 'Score, Slope, Rating\n85, 131, 71.2');
  await expect(page.locator(out)).toContainText('No Handicap Index yet: 1 of at least 3 rounds');
  await page.fill('#in-rounds', '');
  await page.fill('#in-differentials', '1 2 30 31 32 33 34 35 36 37 38 39 40 41 42 43 44 45 46 47 5 6');
  await expect(body).toContainText('Choose "Oldest round first" or "Newest round first"');
  await page.selectOption('#in-order', 'newest-first');
  await expect(page.locator(out)).toContainText('Handicap Index: 24.8');
});

// 11.9 from the round; lowest of 11.9, 14.2, 9.8 minus 2.0
test('golf-handicap-calculator: rounds and ready differentials together', async ({ page }) => {
  await page.goto(`${url}?rounds=85%2071.2%20131&differentials=14.2%2C%209.8`);
  await expect(page.locator(out)).toContainText('Handicap Index: 7.8', { timeout: 15000 });
  await expect(page.locator(out)).toContainText('Rounds (1) and ready differentials (2) were added up: 3 together.');
});

// Rule 5.2a: the lowest of 11.9, 14.2, 9.8 minus 2.0. Rule 5.1a: 113/84 × (110 − 69) = 55.15.
test('golf-handicap-calculator: list numbers, unclear commas and the round in an error', async ({ page }) => {
  await page.goto(url);
  const body = page.locator('body');
  await page.fill('#in-differentials', '1. 11.9\n2. 14.2\n3. 9.8');
  await expect(page.locator('#tool-output .golf-answer')).toHaveText('Handicap Index: 7.8', { timeout: 15000 });
  await expect(page.locator(out)).toContainText('Not used: the list numbers 1 to 3.');
  await page.fill('#in-differentials', '10,5 12.3 9.8');
  await expect(body).toContainText('In "10,5" a comma can separate two values or be a decimal mark');
  await page.fill('#in-differentials', '');
  await page.fill('#in-rounds', '110 69.0 84');
  await expect(page.locator(out)).toContainText('(113 ÷ 84) × (110 − 69.0) ≈ 55.1548');
  await page.fill('#in-rounds', '85 71.2 131; 9O 70.1 125; 88 71 120');
  await expect(body).toContainText('Round 2 ("9O 70.1 125"): the score "9O" is not a number');
});

// By hand, Rule 5.1a: 113/131 × 13.8 = 11.90, 113/125 × 19.9 = 17.99, 113/120 × 17 = 16.01. Rule 5.2a: 11.9 − 2.0.
test('golf-handicap-calculator: rating and slope in front, a Markdown table, and score and slope swapped', async ({ page }) => {
  await page.goto(url);
  const body = page.locator('body');
  await page.fill('#in-rounds', '71.2/131 85');
  await expect(body).toContainText('"71.2/131" with a slash is always Course Rating/Slope Rating', { timeout: 15000 });
  await expect(body).not.toContainText('131 71.2 85. If you mean');
  await page.fill('#in-rounds', '| Score | Rating | Slope |\n|---|---|---|\n| 85 | 71.2 | 131 |\n| 90 | 70.1 | 125 |\n| 88 | 71 | 120 |');
  await expect(page.locator('#tool-output .golf-answer')).toHaveText('Handicap Index: 9.9');
  await page.fill('#in-rounds', '113 72 85');
  await expect(page.locator(out)).toContainText('these numbers also fit in another order');
});
