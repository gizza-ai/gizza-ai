import { test, expect, fillLarge } from './fixtures';

const url = '/tools/semver-range-parser/';
const out = '#tool-output';

// node-semver 7.8.6: validRange('^1.2.3') is '>=1.2.3 <2.0.0-0', maxSatisfying is 1.9.0.
test('semver-range-parser: exact result', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await expect(result).toHaveText('');
  await page.fill('#in-range', '^1.2.3');
  await page.fill('#in-versions', '1.2.2, 1.9.0, 2.0.0, 1.2');
  await expect(result).toContainText('1.9.0 matches', { timeout: 15000 });
  expect(await result.textContent()).toBe(
    `^1.2.3 in npm means >=1.2.3 <2.0.0-0: at least 1.2.3 and below 2.0.0, without prereleases. 1 of 3 versions matches; the highest is 1.9.0. 1.2 was skipped, because it is not a valid version.

Comparators: >=1.2.3 <2.0.0-0
Lowest possible version: 1.2.3
Upper limit: <2.0.0-0
Highest match in your list: 1.9.0
Lowest match in your list: 1.9.0

Your versions, lowest first:
✗ 1.2.2 does not match: too low for >=1.2.3
✓ 1.9.0 matches
✗ 2.0.0 does not match: too high for <2.0.0-0

Not valid versions, skipped:
- 1.2: a version needs three numbers, such as 1.2.0`,
  );
});

// Rust crate semver 1.0.28: 1.2.3 matches 1.3.0. node-semver: it does not.
test('semver-range-parser: deep link and both dialects', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams({ range: '1.2.3', versions: '1.3.0', dialect: 'cargo' })}`);
  const result = page.locator(out);
  await expect(result).toContainText('1.2.3 in Cargo means >=1.2.3, <2.0.0-0', { timeout: 15000 });
  await expect(result).toContainText('✓ 1.3.0 matches');
  await page.selectOption('#in-dialect', 'npm');
  await expect(result).toContainText('1.2.3 in npm means 1.2.3: exactly 1.2.3');
  await expect(result).toContainText('✗ 1.3.0 does not match: too high for 1.2.3');
});

// README of node-semver, Prerelease Tags.
test('semver-range-parser: include prereleases', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-range', '>1.2.3-alpha.3');
  await page.fill('#in-versions', '1.2.3-alpha.7\n3.4.5-alpha.9');
  await expect(result).toContainText('✗ 3.4.5-alpha.9 does not match: a prerelease', { timeout: 15000 });
  await expect(result).toContainText('✓ 1.2.3-alpha.7 matches');
  await expect(result).toContainText('Tick "Include prereleases" to compare');
  await page.check('#in-include_prerelease');
  await expect(result).toContainText('✓ 3.4.5-alpha.9 matches');
  await page.selectOption('#in-dialect', 'cargo');
  await expect(result).toContainText('Include prereleases: only npm has this option');
});

test('semver-range-parser: errors and notes say what to do', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [range, text] of [
    ['>=1.2.0, <2.0.0', 'Version range: ">=1.2.0," is not valid in an npm range: npm ranges have no commas'],
    ['latest', 'a word such as latest is a tag of a package'],
    ['01.2.3', 'numbers cannot have leading zeros'],
    ['1.2.3-2.0.0', 'For a range, put spaces around the hyphen: 1.2.3 - 2.0.0.'],
    ['1.2.3 2.0.0', 'can match no version at all'],
  ]) {
    await page.fill('#in-range', range);
    await expect(result).toContainText(text, { timeout: 15000 });
  }
});

test('semver-range-parser: 2,000 versions, and no more', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  const list = Array.from({ length: 2000 }, (_, i) => `1.${i}.0`);
  await page.fill('#in-range', '<1.500.0');
  await fillLarge(page, '#in-versions', list.join('\n'));
  await expect(result).toContainText('500 of 2000 versions match; the highest is 1.499.0', { timeout: 15000 });
  await fillLarge(page, '#in-versions', `${list.join('\n')}\n2.0.0`);
  await expect(result).toContainText('Versions: there are more than 2000 versions');
});

test('semver-range-parser: every example runs', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [label, text] of [
    ['Caret', '2 of 5 versions match; the highest is 1.9.0'],
    ['Two alternatives', '✓ 3.1.0 matches set 2'],
    ['Prereleases', '3 of 4 versions match; the highest is 3.4.5'],
    ['Cargo.toml', '2 of 3 versions match; the highest is 1.3.0'],
  ]) {
    await page.getByRole('button', { name: label, exact: true }).click();
    await expect(result).toContainText(text, { timeout: 15000 });
  }
});
