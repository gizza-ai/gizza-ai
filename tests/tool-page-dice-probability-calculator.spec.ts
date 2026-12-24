import { test, expect } from './fixtures';

const url = '/tools/dice-probability-calculator/';
const out = '#tool-output';

// Counts out of 1296 from post 107 of the EN World thread "Probability Distribution of Dice":
// https://www.enworld.org/threads/probability-distribution-of-dice.43696/
const DROP_LOWEST = [1, 4, 10, 21, 38, 62, 91, 122, 148, 167, 172, 160, 131, 94, 54, 21];

test('dice-probability-calculator: 4d6 drop lowest has the published counts', async ({ page }) => {
  await page.goto(url);
  await expect(page.locator(out)).toHaveText('');
  await page.fill('#in-dice', '4d6dl1');
  const table = page.locator('.dice-table');
  await expect(page.locator(out)).toContainText('Average: 12.2446', { timeout: 15000 });
  await expect(table).toBeVisible();
  await expect(page.locator(out)).toContainText('Equally likely outcomes: 1296');
  const rows = ((await table.textContent()) ?? '').split('\n').slice(1).map((line) => line.trim().split(/\s+/));
  expect(rows.map((r) => Number(r[0]))).toEqual(DROP_LOWEST.map((_, i) => i + 3));
  expect(rows.map((r) => Number(r[1]))).toEqual(DROP_LOWEST);
  expect(rows[15].slice(0, 5)).toEqual(['18', '21', '1.6204%', '1.6204%', '100%']);
});

test('dice-probability-calculator: exact text, and the download has all of it', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-dice', '1d4');
  await page.fill('#in-target', '3');
  await expect(page.locator(out)).toContainText('At least 3', { timeout: 15000 });
  const text = [
    'Roll: 1d4',
    'Average: 2.5',
    'Standard deviation: 1.118 (variance 1.25)',
    'Lowest and highest total: 1 and 4',
    'Median: 2.5',
    'Most likely: all totals are equally likely (25.0000% each)',
    'Equally likely outcomes: 4',
    '',
    'At least 3: 50.0000% (2 of 4)',
    'More than 3: 25.0000% (1 of 4)',
    'Exactly 3: 25.0000% (1 of 4)',
    'At most 3: 75.0000% (3 of 4)',
    'Less than 3: 50.0000% (2 of 4)',
    '',
    'Total  Ways   Exactly  At least   At most',
    `    1     1  25.0000%      100%  25.0000%  ${'█'.repeat(30)}`,
    `    2     1  25.0000%  75.0000%  50.0000%  ${'█'.repeat(30)}`,
    `    3     1  25.0000%  50.0000%  75.0000%  ${'█'.repeat(30)}`,
    `    4     1  25.0000%  25.0000%      100%  ${'█'.repeat(30)}`,
  ].join('\n');
  await expect(page.locator('.dice-table')).toBeVisible();
  expect(await page.locator(out).textContent()).toBe(text);
  const saved = await page.locator('a[data-text-download]').evaluate(async (a) => (await fetch((a as HTMLAnchorElement).href)).text());
  expect(saved).toBe(text);
});

// calculover.com: 2d6+3 reaches 10 with 21 of 36 outcomes.
test('dice-probability-calculator: deep link', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams({ dice: '2d6+3', target: '10', max_rows: '3' })}`);
  await expect(page.locator(out)).toContainText('At least 10: 58.3333% (21 of 36)', { timeout: 15000 });
  await expect(page.locator(out)).toContainText('only 3 of the 11 possible totals, from 9 to 11');
});

test('dice-probability-calculator: the examples for the CLI and the link work', async ({ page }) => {
  await page.goto(url);
  await expect(page.locator('.tool-cli-code').first()).toContainText('gizza tool dice-probability-calculator "4d6dl1"');
  const link = (await page.locator('.tool-cli-code').filter({ hasText: /\/tools\/.*\?/ }).textContent()) ?? '';
  await page.goto(link.trim().slice(link.trim().indexOf('/tools/')));
  await expect(page.locator(out)).toContainText('At least 15: 23.1481% (300 of 1296)', { timeout: 15000 });
});

test('dice-probability-calculator: example chips replace each other', async ({ page }) => {
  await page.goto(url);
  for (const [name, text] of [
    // MathWorld: 10 and 11 have 1/8 each.
    ['3d6', 'Most likely: 10 and 11 (12.5000% each)'],
    ['Ability score: 4d6, drop lowest', 'At least 15: 23.1481%'],
    // 1 - (9/20)^2 and (11/20)^2
    ['Advantage + 5 against 15', 'At least 15: 79.7500%'],
    ['Disadvantage + 5 against 15', 'At least 15: 30.2500%'],
    // Python with icepool 2.2.2
    ['Fireball: 8d6', 'At least 28: 54.0472%'],
    ['Mixed dice', 'Average: 14.5'],
    ['Four Fate dice', 'At least 2: 18.5185% (15 of 81)'],
    ['Starting gold: 5d4 × 10', 'Lowest and highest total: 50 and 200'],
  ]) {
    await page.getByRole('button', { name, exact: true }).click();
    await expect(page.locator(out)).toContainText(text, { timeout: 15000 });
  }
});

test('dice-probability-calculator: two readings are refused or named', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [dice, text] of [
    ['4d6d1', 'd1 was read as dl1, drop the lowest 1'],
    ['4d6k3', 'k3 was read as kh3, keep the highest 3'],
    ['2d20kl', 'kl was read as kl1, keep the lowest 1'],
    ['d66', 'write 1d6*10 + 1d6'],
    ['2*3d6', 'the total of one roll times 2'],
    ['5d4x10', 'To multiply the total write *'],
    ['5d10>=8', 'enter the number as target'],
    ['2d6/2', 'Division is not supported'],
    ['1d1,000', 'without thousands separators'],
    ['2d6 d8', 'write a plus: 2d6 + 1d8'],
    ['4d6kh3dl1', 'are not clear'],
    ['3d6!', 'Exploding dice are not supported'],
    ['1d20 adv', 'For advantage write 2d20kh1'],
    ['0d6', 'at least 1 die'],
    ['é', '"é" at position 1'],
    ['4'.repeat(201), 'at most 200 characters'],
    ['3D6', 'Roll: 3d6'],
  ]) {
    await page.fill('#in-dice', dice);
    await expect(result).toContainText(text, { timeout: 15000 });
  }
  await expect(page.locator('.dice-table')).toBeVisible();
  for (const [target, text] of [
    ['1,500', 'thousands separators'],
    ['15+', 'one whole number'],
    ['19', 'A total of exactly 19 is not possible'],
    ['-1', 'At least -1: 100% (216 of 216)'],
  ]) {
    await page.fill('#in-target', target);
    await expect(result).toContainText(text);
  }
});

test('dice-probability-calculator: largest rolls', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-max_rows', '10001');
  for (const [dice, text] of [
    ['101d6', 'At most 100 dice'],
    ['100d6', 'Average: 350'],
    ['10d1000', 'Lowest and highest total: 10 and 10000'],
    // icepool 2.2.2: 743.0785714285714
    ['20d100kh10', 'Average: 743.0786'],
    ['21d100kh10', 'At most 20 dice'],
  ]) {
    await page.fill('#in-dice', dice);
    await expect(result).toContainText(text, { timeout: 20000 });
  }
});

test('dice-probability-calculator: the table scrolls on a phone', async ({ page }) => {
  await page.setViewportSize({ width: 360, height: 740 });
  try {
    await page.goto(`${url}?dice=4d6dl1`);
    await expect(page.locator('.dice-table')).toBeVisible({ timeout: 15000 });
    expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(360);
    expect(await page.locator('.dice-table').evaluate((t) => getComputedStyle(t).whiteSpace)).toBe('pre');
  } finally {
    await page.setViewportSize({ width: 1280, height: 720 });
  }
});
