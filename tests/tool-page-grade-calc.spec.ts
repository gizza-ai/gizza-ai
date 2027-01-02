import { test, expect, fillLarge } from './fixtures';

const url = '/tools/grade-calc/';
const out = '#tool-output';

// rogerhub.com final grade calculator: 88 now, 25% final, 90 wanted needs 96.
test('grade-calc: exact text', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-current', '88');
  await page.fill('#in-final_weight', '25');
  await page.fill('#in-target', '90');
  await expect(result).toContainText('You need at least 96% on the final', { timeout: 15000 });
  expect(await result.textContent()).toBe(
    'You need at least 96% on the final to finish with 90%.\n\n' +
      'Current grade: 88% (75% of the course is graded)\nBest still possible: 91%\nWorst still possible: 66%\n\n' +
      'Calculation\nNeeded: (90 − 88 × 75%) ÷ 25% = (90 − 66) ÷ 25% = 96\n\n' +
      'Score on the final → course grade\n100% → 91%\n90% → 88.5%\n80% → 86%\n70% → 83.5%\n60% → 81%\n50% → 78.5%\n0% → 66%',
  );
  await page.fill('#in-final_points', '80');
  await expect(result).toContainText('That is 76.8 of 80 points, so 77 if only whole points are given.');
});

// By hand: 180/200 and 85/100 are 265 of 300 points; 360 of 400 is 90%, so 95 are missing.
test('grade-calc: deep link with categories, target and total', async ({ page }) => {
  const categories = encodeURIComponent('Homework, 180/200\nMidterm, 85/100');
  await page.goto(`${url}?categories=${categories}&target=90&weights_total=400`);
  const result = page.locator(out);
  await expect(result).toContainText('You need at least 95%', { timeout: 15000 });
  await expect(result).toContainText('That is 95 of 100 points.');
  await expect(result).toContainText('The other 100 were treated as not graded yet.');
});

test('grade-calc: the example link on the page works', async ({ page }) => {
  await page.goto(url);
  const link = (await page.locator('.tool-cli-code').filter({ hasText: '?' }).first().textContent()) ?? '';
  await page.goto(link.trim().slice(link.trim().indexOf('/tools/')));
  // (90 − 50.8) ÷ 0.4 = 98, by hand.
  await expect(page.locator(out)).toContainText('at least 98% on Final', { timeout: 15000 });
});

test('grade-calc: the fields for the final come first', async ({ page }) => {
  await page.goto(url);
  await expect(page.locator('#in-current')).toBeVisible();
  const ids = () => page.locator('[id^="in-"]').evaluateAll((all) => all.map((el) => el.id.slice(3)));
  await expect.poll(ids).toEqual(['current', 'final_weight', 'target', 'final_points', 'categories', 'weights_total', 'max_grade']);
  // The script that moves the list must not take the focus from someone who is typing in it.
  let release = () => {};
  const held = new Promise<void>((resolve) => (release = resolve));
  await page.route('**/custom.js', async (route) => {
    await held;
    await route.continue();
  });
  await page.goto(url, { waitUntil: 'commit' });
  await page.locator('#in-categories').focus();
  release();
  await expect.poll(ids).toEqual(['current', 'final_weight', 'target', 'final_points', 'categories', 'weights_total', 'max_grade']);
  await expect(page.locator('#in-categories')).toBeFocused();
  await page.unroute('**/custom.js');
});

// Worked by hand: 96; (85 − 50.8) ÷ 0.4 = 85.5; 360 − 265 = 95 points; (8 − 4.5) ÷ 0.4 = 8.75.
test('grade-calc: example chips', async ({ page }) => {
  await page.goto(url);
  for (const [name, text] of [
    ['88% now, final counts 25%, want 90%', 'at least 96% on the final'],
    ['Weighted categories', 'at least 85.5% on Final (40% of the grade)'],
    ['Course counted in points', 'That is 95 of 100 points.'],
    ['Grades from 0 to 10', 'at least 8.75 on the final to finish with 8 (highest grade: 10)'],
  ]) {
    await page.getByRole('button', { name, exact: true }).click();
    await expect(page.locator(out)).toContainText(text, { timeout: 15000 });
  }
});

test('grade-calc: final exam cases', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [current, weight, target, text] of [
    // The first four: rogerhub.com gives 350, -255, 92.83 (nearest) and 20% for 100 of 500 points.
    ['50', '10', '80', 'You would need 350% on the final to finish with 80%. That is more than 100%'],
    ['95', '10', '60', 'You already have your target of 60%. Even with 0% on the final you finish with 85.5%.'],
    ['89.5', '15', '90', 'at least 92.84% (rounded up)'],
    ['352/400', '100/500', '90', 'at least 98% on the final'],
    ['88', '0.25', '90', '0.25 was read as 25%'],
    ['88', '1', '90', '1 can be 1% or the whole grade'],
    ['0.88', '25', '0.9', '0.88 is 88%'],
    ['0.9', '25', '90', '0.9 can be 0.9% or 90%'],
    ['7.5', '40', '8', 'Set max_grade (highest possible grade)'],
    ['87,5', '20', '87.5', '"87,5" was read as 87.5'],
    ['88', '25', 'A-', 'is a letter grade'],
    ['352', '25', '90', 'like 45/50'],
    ['-5', '25', '90', 'is negative'],
    ['88', '120', '90', 'more than 100% of the grade'],
    ['88', '25', '', 'You can still finish between 66% and 91%.'],
  ]) {
    await page.fill('#in-current', current);
    await page.fill('#in-final_weight', weight);
    await page.fill('#in-target', target);
    await expect(result).toContainText(text, { timeout: 15000 });
  }
});

test('grade-calc: categories', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [categories, text] of [
    // rapidtables.com weighted average example: 81.5.
    ['Homework, 90, 20%\nMidterm, 75, 30%\nFinal, 82, 50%', 'Your course grade is 81.5%.'],
    ['Homework, 92, 20\nMidterm, 78, 30', 'The weights add up to 50%, not 100%. The other 50% was treated as not graded yet.'],
    ['Homework, 90, 60\nExam, 80, 50', 'The weights add up to 110%, more than 100%'],
    ['Homework, 30, 92\nExam, 70, 80', 'Add a first line that says it'],
    ['Name, Weight, Score\nHomework, 30, 92\nExam, 70, 80', 'Your course grade is 83.6%.'],
    ['Exam 1 90', 'can be read in two ways'],
    ['Prüfung 😀\t90\t100%', 'Your course grade is 90%.'],
  ]) {
    await page.fill('#in-categories', categories);
    await expect(result).toContainText(text, { timeout: 15000 });
  }
  await page.fill('#in-current', '88');
  await expect(result).toContainText('The list of categories was used.');
});

test('grade-calc: limits', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await fillLarge(page, '#in-categories', 'HW, 90, 0.5%\n'.repeat(200));
  await expect(result).toContainText('Your course grade is 90%.', { timeout: 20000 });
  await fillLarge(page, '#in-categories', 'HW, 90, 0.4%\n'.repeat(201));
  await expect(result).toContainText('more than the limit of 200', { timeout: 20000 });
  await fillLarge(page, '#in-categories', '9'.repeat(20001));
  await expect(result).toContainText('longer than 20000 characters', { timeout: 20000 });
});

// The slowest lists that are accepted. Expected values: Python 3 fractions.Fraction (89.95 and 90.19999…).
test('grade-calc: the slowest lists do not freeze the page', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  const long = (n: bigint) => `${n / 10n ** 9n}.${String(n % 10n ** 9n).padStart(9, '0')}`;
  const lines = Array.from({ length: 200 }, (_, i) => {
    const got = long(8n * 10n ** 17n + 1n + BigInt(i) * (10n ** 15n + 2n));
    const max = long(10n ** 18n - 1n - 2n * BigInt(i));
    return `Q,${got}/${max},0.4${String(i).padStart(8, '0')}%`;
  });
  await page.fill('#in-target', '90');
  await fillLarge(page, '#in-categories', lines.join('\n'));
  await expect(result).toContainText('at least 90.2% (rounded up)', { timeout: 20000 });
  await expect(result).toContainText('Current grade: 89.95%');
  // By hand: one category that counts for everything gives its own score.
  await fillLarge(page, '#in-categories', `x 1${'/ 1'.repeat(6660)}, 85, 100%`);
  await expect(result).toContainText('Your course grade is 85%.', { timeout: 20000 });
});
