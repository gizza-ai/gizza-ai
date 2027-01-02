import { test, expect } from './fixtures';

const url = '/tools/bowling-score-calculator/';
const out = '#tool-output';
const answer = '#tool-output .bs-answer';

test('bowling-score-calculator: finished game', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-games', 'X 7/ 9- X -8 8/ -6 X X X81');
  await expect(page.locator(answer)).toHaveText('Final score 167', { timeout: 15000 });
  const text = (await page.locator(out).textContent()) ?? '';
  expect(text.trim().split('\n')).toEqual([
    'Final score 167',
    '',
    'Frame  Rolls  Points             Total',
    '    1  X      10 + 7 + 3 = 20       20',
    '    2  7/     10 + 9 = 19           39',
    '    3  9-     9 + 0 = 9             48',
    '    4  X      10 + 0 + 8 = 18       66',
    '    5  -8     0 + 8 = 8             74',
    '    6  8/     10 + 0 = 10           84',
    '    7  -6     0 + 6 = 6             90',
    '    8  X      10 + 10 + 10 = 30    120',
    '    9  X      10 + 10 + 8 = 28     148',
    '   10  X81    10 + 8 + 1 = 19      167',
  ]);
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
});

// By hand: 20 + 19 + 9 = 48 so far, and seven more strike frames of 30.
test('bowling-score-calculator: link with an unfinished game', async ({ page }) => {
  await page.goto(`${url}?games=10%207%203%209%200%2010%2010`);
  await expect(page.locator(answer)).toHaveText('Not finished: 48 so far, highest possible 258', { timeout: 15000 });
  await expect(page.locator(out)).toContainText('Waiting for bonus  frame 4 (1 more roll), frame 5 (2 more rolls)');
  await expect(page.locator(out)).toContainText('Lowest possible    78, if every roll from here takes none');
  await expect(page.locator(out)).toContainText('Next roll          frame 6, roll 1, 10 pins standing');
});

test('bowling-score-calculator: two players', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-games', 'Anna: 14 45 6/ 5/ X -1 7/ 6/ X 2/6\nBen: X X X X X X X X X X X X');
  await expect(page.locator(answer)).toContainText('Anna: Final score 133', { timeout: 15000 });
  await expect(page.locator(answer)).toContainText('Ben: Final score 300');
});

test('bowling-score-calculator: errors and notes', async ({ page }) => {
  await page.goto(url);
  const body = page.locator('body');
  await page.fill('#in-games', 'X 7/ 95');
  await expect(body).toContainText('Frame 3: 5 pins after 9 is too many: only 1 pin is standing.', { timeout: 15000 });
  await page.fill('#in-games', 'X 10 9-');
  await expect(body).toContainText('"10" is unclear: it can be a strike, or 1 pin and then none.');
  await page.fill('#in-games', '0 10 3 4');
  await expect(page.locator(out)).toContainText('Frame 1: 0 and then 10 is a spare, not a strike');
});
