import { test, expect } from './fixtures';

const url = '/tools/net-run-rate/';
const out = '#tool-output';
const late = { timeout: 15000 };

// Wikipedia, "Net run rate": 5.74 − 4.86 = 0.88, and 552/100 − 510/97.333 = 0.28
test('net-run-rate: exact result, and the overs are asked for', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-matches', '287/6 in 50, 243/8 in 50\n265/8 in 50, 267/5 in 47.2');
  await expect(result).toContainText('Enter the overs per innings', late);
  await expect(result).not.toHaveClass(/error/);
  await page.fill('#in-overs_per_innings', '50');
  await expect(result).toContainText('+0.280', late);
  expect(await result.textContent()).toBe(
    [
      'Net run rate (2 matches): +0.280',
      '',
      'Your team  552 runs in 100 = 5.520',
      'Opponents  510 runs in 97.2 = 5.240',
      '',
      'Match 1: +0.880',
      '  Your team  287/6 in 50 = 5.740',
      '  Opponent   243/8 in 50 = 4.860',
      '',
      'Match 2: -0.341',
      '  Your team  265/8 in 50 = 5.300',
      '  Opponent   267/5 in 47.2 = 5.641',
      '',
      'Note: Taken as a chase that reached its target, which counts over the overs faced: Match 2 (267/5 in 47.2). If rain shortened the match, add the overs a side after a slash, such as "149 in 44/44".',
    ].join('\n'),
  );
});

// Wikipedia: 127/50 − 128/30.833 = −1.61
test('net-run-rate: deep link with an all-out side', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams({ matches: '127 all out in 25.1, 128/3 in 30.5', overs_per_innings: '50' })}`);
  const result = page.locator(out);
  await expect(result).toContainText('Net run rate: -1.611', late);
  await expect(result).toContainText('127 all out in 25.1, counts as 50 = 2.540');
});

// Wikipedia: 1016/238.333 − 851/250 = 0.859
test('net-run-rate: example chips replace each other', async ({ page }) => {
  await page.goto(url);
  for (const [name, text] of [
    ['South Africa, World Cup 1999', 'Net run rate (5 matches): +0.859'],
    ['All out', 'Net run rate: -1.611'],
    ['Two one-day matches', 'Net run rate (2 matches): +0.280'],
  ]) {
    await page.getByRole('button', { name, exact: true }).click();
    await expect(page.locator(out)).toContainText(text, late);
  }
});

test('net-run-rate: unclear input is refused or named', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-overs_per_innings', '50');
  for (const [matches, message] of [
    ['287/6 in 47.6, 243/8 in 50', '0 to 5'],
    ['3/8 in 2, 9 in 1', 'both numbers are 10 or less'],
    ['45, 50, 46, 12', 'whether the side was all out'],
    ['119 (19 ov), 113/7 (20 ov)', 'whether the side was all out'],
    ['243/8 in 47.2, 287/6 in 50', 'the innings was not finished'],
    ['287 in 50, 243 in 50, 100 in 20, 90 in 20', 'a second match needs its own line'],
    ['India: 254/6 in 47.2, 253/5 in 50', 'before the colon'],
    ['287/6 in 50', 'there is only one innings'],
  ]) {
    await page.fill('#in-matches', matches);
    await expect(result).toContainText(message, late);
    await expect(result).toHaveClass(/error/);
  }
});

// Wikipedia, 2024 Men's T20 World Cup, Group A: India's published net run rate is 1.137. It beat Pakistan
// by 6 runs after it was all out in 19 overs.
test('net-run-rate: all-out side that won by six runs', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-overs_per_innings', '20');
  await page.fill('#in-matches', '97/2 in 12.2, 96 all out in 16\n119 all out in 19, 113/7 in 20\n111/3 in 18.2, 110/8 in 20');
  await expect(page.locator(out)).toContainText('Net run rate (3 matches): +1.137', late);
  // ICC 16.10.2: 120/20 − 60/20 = 3
  await page.fill('#in-matches', '120, 20, 60, 20');
  await expect(page.locator(out)).toContainText('Net run rate: +3.000', late);
});
