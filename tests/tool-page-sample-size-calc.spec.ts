import { test, expect } from './fixtures';

const url = '/tools/sample-size-calc/';
const out = '#tool-output';

// Krejcie & Morgan (1970), table 1: 20,000 people need 377 at ±5% and 95%.
test('sample-size-calc: exact result for a survey', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await expect(page.locator('#in-study')).toHaveValue('survey_percentage');
  await expect(result).toHaveText('');
  await page.fill('#in-margin_of_error', '5%');
  await expect(result).toContainText('Sample size: 385 completed responses', { timeout: 15000 });
  await page.fill('#in-population', '20000');
  await page.fill('#in-response_rate', '25%');
  await expect(result).toContainText('To invite');
  expect(await result.textContent()).toBe(
    'Sample size: 377 completed responses\n\n- Margin of error: ±5 percentage points\n- Confidence level: 95% (z = 1.960)\n- Expected percentage: 50% (not given, so the most cautious value)\n- Population: 20,000 people\n- To invite: 1,508 people at a response rate of 25%',
  );
});

// R manual, power.prop.test(p1 = .50, p2 = .75, power = .90): n = 76.7 per group.
test('sample-size-calc: deep link for an A/B test', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams({ study: 'compare_percentages', expected_percentage: '50%', difference: '25 points', power: '90%' })}`);
  const result = page.locator(out);
  await expect(result).toContainText('Sample size: 77 per group, 154 in total', { timeout: 15000 });
  await expect(result).toContainText('To detect: 50% against 75% (+25 percentage points, +50% relative)');
});

// Shown: only the fields of the study, and any other field that is filled in.
test('sample-size-calc: every study, in both directions', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  const visible = async (names: string[]) => {
    for (const name of ['expected_percentage', 'standard_deviation', 'margin_of_error', 'difference', 'difference_type', 'population', 'power', 'sides']) {
      await expect(page.locator(`#in-${name}`)).toBeVisible({ visible: names.includes(name) });
      await expect(page.locator(`label[for="in-${name}"]`)).toBeVisible({ visible: names.includes(name) });
    }
  };
  await visible(['expected_percentage', 'margin_of_error', 'population']);
  await expect(page.locator('#in-margin_of_error')).toHaveAttribute('placeholder', '5%');
  await page.fill('#in-sample_size', '1,000');
  await expect(result).toContainText('Margin of error: ±3.1 percentage points', { timeout: 15000 });
  await expect(result).toContainText('Number of people you have: 1,000 was read as 1000');

  await page.selectOption('#in-study', 'survey_average');
  await visible(['standard_deviation', 'margin_of_error', 'population']);
  await expect(result).toContainText('Standard deviation is missing');
  await page.fill('#in-standard_deviation', '15');
  await expect(result).toContainText('Margin of error: ±0.93');
  await page.fill('#in-sample_size', '');
  await page.fill('#in-margin_of_error', '2.5');
  await expect(result).toContainText('Sample size: 139 completed responses');

  // A field of another study stays visible while it is filled in.
  await page.selectOption('#in-study', 'compare_averages');
  await expect(result).toContainText('Margin of error is not used for an A/B test');
  await expect(page.locator('#in-margin_of_error')).toBeVisible();
  await page.fill('#in-margin_of_error', '');
  await page.fill('#in-difference', '7.5');
  // Cohen (1992): an effect size of 0.5 needs 64 per group; one-sided 51 (statsmodels: 50.2).
  await expect(result).toContainText('Sample size: 64 per group, 128 in total');
  await visible(['standard_deviation', 'difference', 'power', 'sides']);
  await page.selectOption('#in-sides', 'one-sided');
  await expect(result).toContainText('Sample size: 51 per group');
  await page.fill('#in-difference', '');
  await page.fill('#in-sample_size', '64');
  await page.selectOption('#in-sides', 'two-sided');
  await expect(result).toContainText('Smallest detectable difference: 7.49');

  // A field does not disappear while someone types in it.
  await page.fill('#in-standard_deviation', '');
  await page.selectOption('#in-study', 'compare_percentages');
  await expect(page.locator('#in-standard_deviation')).toBeVisible();
  await page.focus('#in-study');
  await visible(['expected_percentage', 'difference', 'difference_type', 'power', 'sides']);
  await expect(page.locator('label[for="in-expected_percentage"]')).toHaveText('Current percentage');
  await page.fill('#in-expected_percentage', '10%');
  await page.fill('#in-sample_size', '3213');
  await expect(result).toContainText('Drop: 2 percentage points (10% to 8%, 20% relative)');
});

test('sample-size-calc: two readings are refused or named', async ({ page }) => {
  await page.goto(`${url}?study=compare_percentages&expected_percentage=10%25&difference=20%25`);
  const result = page.locator(out);
  await expect(result).toContainText('could be 20 percentage points (10% to 30%) or 20% of the current percentage (10% to 12%)', { timeout: 15000 });
  await expect(result).toContainText('or choose which of the two you mean in the list');
  await page.selectOption('#in-difference_type', 'relative');
  await expect(result).toContainText('Sample size: 3,841 per group');
  await page.selectOption('#in-difference_type', 'points');
  await expect(result).toContainText('To detect: 10% against 30%');

  await page.goto(`${url}?margin_of_error=5%25`);
  await expect(result).toContainText('Sample size: 385', { timeout: 15000 });
  for (const [field, value, message] of [
    ['margin_of_error', '0.05', 'Margin of error: "0.05" could be 5% or 0.05%'],
    ['margin_of_error', '3-5%', 'is a range'],
    ['expected_percentage', '0.5', 'Expected or current percentage: "0.5" could be 50% or 0.5%'],
    ['population', '1.500', 'Population: "1.500" could be 1500 or 1.500'],
    ['population', '1,500', 'Population: 1,500 was read as 1500'],
    ['response_rate', '1', 'Response rate: "1" could be 100% or 1%'],
    ['confidence', '0.99', 'Confidence level: 0.99 was read as 99%'],
    ['confidence', '5%', 'is a confidence level of 95%'],
    ['sample_size', '100', 'Margin of error and Number of people you have are both filled in'],
  ]) {
    const input = page.locator(`#in-${field}`);
    const before = await input.inputValue();
    await input.fill(value);
    await expect(result).toContainText(message);
    await expect(result).not.toContainText('_');
    await input.fill(before);
    await expect(result).toContainText('Sample size: 385');
  }
});

// The page prints a link as an example; it must work as it is.
test('sample-size-calc: the printed example link works', async ({ page }) => {
  await page.goto(url);
  const link = (await page.locator('pre').allTextContents()).find((t) => t.includes('/tools/sample-size-calc/?'));
  await page.goto(link!.slice(link!.indexOf('/tools/')).trim());
  await expect(page.locator(out)).toContainText('Sample size: 377 completed responses', { timeout: 15000 });
  await expect(page.locator(out)).toContainText('To invite: 1,508 people');
  await expect(page.locator('#in-difference')).toBeHidden();
});

test('sample-size-calc: example chips', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [label, text] of [
    ['Survey: ±5%, 20,000 people', 'Sample size: 377 completed responses'],
    ['Margin of error of 1,000 answers', 'Margin of error: ±3.1 percentage points'],
    ['A/B test: 10% to 12%', 'Sample size: 3,841 per group, 7,682 in total'],
    ['Two averages: effect size 0.5', 'Sample size: 64 per group, 128 in total'],
  ]) {
    await page.getByRole('button', { name: label }).click();
    await expect(result).toContainText(text, { timeout: 15000 });
    await expect(result).not.toHaveClass(/error/);
  }
});
