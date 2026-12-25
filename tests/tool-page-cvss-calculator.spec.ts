import { test, expect } from './fixtures';

const url = '/tools/cvss-calculator/';
const out = '#tool-output';
const critical = 'CVSS:3.1/AV:N/AC:L/PR:N/UI:N/S:U/C:H/I:H/A:H';

// All scores here: FIRST's own calculator code (first.org/cvss/calculator/cvsscalc31.js),
// and for CVE numbers also FIRST's "CVSS v3.1 Examples".
test('cvss-calculator: exact result', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-vector', `${critical}/E:P/RL:O/RC:C`);
  await expect(result).toContainText('Temporal metrics', { timeout: 15000 });
  expect(await result.textContent()).toBe(
    [
      'Base score: 9.8 (Critical)',
      'Temporal score: 8.8 (High)',
      '',
      `Vector: ${critical}/E:P/RL:O/RC:C`,
      'Subscores: impact 5.9, exploitability 3.9',
      '',
      'Base metrics',
      '- Attack Vector (AV): Network, weight 0.85',
      '- Attack Complexity (AC): Low, weight 0.77',
      '- Privileges Required (PR): None, weight 0.85',
      '- User Interaction (UI): None, weight 0.85',
      '- Scope (S): Unchanged',
      '- Confidentiality (C): High, weight 0.56',
      '- Integrity (I): High, weight 0.56',
      '- Availability (A): High, weight 0.56',
      '',
      'Temporal metrics',
      '- Exploit Code Maturity (E): Proof-of-Concept, weight 0.94',
      '- Remediation Level (RL): Official Fix, weight 0.95',
      '- Report Confidence (RC): Confirmed, weight 1',
    ].join('\n'),
  );
  // The lists follow the text field.
  await expect(page.locator('select[name="E"]')).toHaveValue('P');
  await expect(page.locator('select[name="AC"]')).toHaveValue('L');
  await expect(page.getByRole('link', { name: 'Download' })).toBeVisible();
});

// CVE-2013-0375 in FIRST's examples: 6.4, with a changed scope.
test('cvss-calculator: deep link', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams({ vector: 'CVSS:3.1/AV:N/AC:L/PR:L/UI:N/S:C/C:L/I:L/A:N' })}`);
  const result = page.locator(out);
  await expect(result).toContainText('Base score: 6.4 (Medium)', { timeout: 15000 });
  await expect(result).toContainText('Temporal score: 6.4 (Medium), same as base');
  await expect(result).toContainText('Privileges Required (PR): Low, weight 0.68');
});

test('cvss-calculator: pick the metrics', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  const pick = (name: string, value: string) => page.locator(`.cvss-picker select[name="${name}"]`).selectOption(value);
  await expect(page.locator('.cvss-picker select')).toHaveCount(22, { timeout: 15000 });
  for (const [name, value] of [['AV', 'N'], ['AC', 'L'], ['PR', 'L'], ['UI', 'N'], ['S', 'C'], ['C', 'H'], ['I', 'H']]) await pick(name, value);
  await expect(page.locator('.cvss-hint')).toHaveText('Choose 1 more base metric to get a score.');
  await expect(result).toBeEmpty();
  await pick('A', 'H');
  await expect(page.locator('#in-vector')).toHaveValue('CVSS:3.1/AV:N/AC:L/PR:L/UI:N/S:C/C:H/I:H/A:H');
  await expect(result).toContainText('Base score: 9.9 (Critical)');
  await expect(page.locator('.cvss-hint')).toBeEmpty();
  await page.getByText('Temporal metrics (optional)').click();
  await pick('E', 'P');
  await expect(result).toContainText('Temporal score: 9.4 (Critical)');
  await page.getByText('Environmental metrics (optional)').click();
  await pick('MS', 'U');
  await expect(result).toContainText('Environmental score: 8.3 (High)');
  // Text to lists, back to a vector without the optional metrics.
  await page.fill('#in-vector', 'CVSS:3.1/AV:P/AC:H/PR:H/UI:R/S:U/C:L/I:N/A:N');
  await expect(result).toContainText('Base score: 1.6 (Low)');
  await expect(page.locator('select[name="AV"]')).toHaveValue('P');
  await expect(page.locator('select[name="MS"]')).toHaveValue('');
  await page.getByRole('button', { name: 'Reset' }).click();
  await expect(page.locator('select[name="AV"]')).toHaveValue('');
  await expect(result).toBeEmpty();
});

test('cvss-calculator: every value of the temporal metrics', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [metric, temporal] of [
    ['E:X', '9.8'], ['E:H', '9.8'], ['E:F', '9.6'], ['E:P', '9.3'], ['E:U', '9.0'],
    ['RL:X', '9.8'], ['RL:U', '9.8'], ['RL:W', '9.6'], ['RL:T', '9.5'], ['RL:O', '9.4'],
    ['RC:X', '9.8'], ['RC:C', '9.8'], ['RC:R', '9.5'], ['RC:U', '9.1'],
  ]) {
    await page.fill('#in-vector', `${critical}/${metric}`);
    await expect(result).toContainText(`Temporal score: ${temporal} (Critical)`, { timeout: 15000 });
  }
});

test('cvss-calculator: wrong or unclear input', async ({ page }) => {
  await page.goto(url);
  const input = page.locator('#in-vector');
  const result = page.locator(out);
  for (const [vector, message] of [
    [`${critical}/AV:L`, 'twice, as AV:N and AV:L'],
    ['CVSS:3.1/AV:N/AC:L/UI:N/S:U/C:H/I:H/A:H', 'missing: PR (Privileges Required).'],
    [`${critical}/`, 'empty place'],
    [`9.8/${critical}`, 'text before the vector'],
    [`${critical} CRITICAL`, 'space or line break'],
    ['AV:N/AC:L/Au:N/C:P/I:P/A:P', 'is from CVSS v2'],
    ['CVSS:4.0/AV:N/AC:L/AT:N/PR:N/UI:N/VC:H/VI:H/VA:H/SC:N/SI:N/SA:N', 'v4.0 vector'],
    [`${critical}/${'E:P/'.repeat(80)}`, 'longer than 300 characters'],
    ['CVSS:3.1/AV:Ñ', '"AV:Ñ" is not valid'],
  ]) {
    await input.fill(vector);
    await expect(result).toContainText(message, { timeout: 15000 });
    await expect(result).toHaveClass(/error/);
  }
  await input.fill(critical.replace('CVSS:3.1/', ''));
  await expect(result).toContainText('Base score: 9.8');
  await expect(result).toContainText('read as v3.1');
  await expect(result).not.toHaveClass(/error/);
  await input.fill(critical.replace('3.1', '3.0'));
  await expect(result).toContainText('This is a v3.0 vector.');
});

test('cvss-calculator: example chips', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [label, text] of [
    ['Heartbleed (CVE-2014-0160)', 'Base score: 7.5 (High)'],
    ['With temporal metrics', 'Temporal score: 8.8 (High)'],
    ['With environmental metrics', 'Environmental score: 7.6 (High)'],
  ]) {
    await page.getByRole('button', { name: label }).click();
    await expect(result).toContainText(text, { timeout: 15000 });
    await expect(result).not.toHaveClass(/error/);
  }
});
