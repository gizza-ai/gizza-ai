import { test, expect, fillLarge } from './fixtures';
import { readFile } from 'node:fs/promises';

const url = '/tools/beam-deflection-calculator/';
const out = '#tool-output';
const picture = '.bd-picture img';

// beam-calculator.github.io (2026-12-24): 6 m, 5 kN/m, 210 GPa, 8500 cm⁴ give 4.73 mm.
test('beam-deflection-calculator: exact result and diagrams', async ({ page }) => {
  await page.goto(url);
  await expect(page.locator(picture)).toBeHidden();
  await page.fill('#in-span', '6 m');
  await expect(page.locator(out)).toHaveText('');
  await page.fill('#in-loads', '5 kN/m');
  await expect(page.locator(out)).toContainText('Largest deflection: 84.375 kN·m³ / EI down', { timeout: 15000 });
  await page.fill('#in-elastic_modulus', '210 GPa');
  await page.fill('#in-section', '8500 cm4');
  await expect(page.locator(out)).toContainText('4.72689 mm');
  expect(await page.locator(out).textContent()).toBe(
    [
      'Largest deflection: 4.72689 mm down, at 3 m (span/1269)',
      'Largest sagging moment: 22.5 kN·m, at 3 m',
      'Largest positive shear: 15 kN, at 0 m',
      'Largest negative shear: -15 kN, at 6 m',
      'Bending stress: also enter depth to get it',
      '',
      'Reaction at the left support: 15 kN up',
      'Reaction at the right support: 15 kN up',
      'Slope at the left support: 0.00252101 rad (0.144443°) clockwise',
      'Slope at the right support: 0.00252101 rad (0.144443°) counterclockwise',
      '',
      'Used for this result',
      'Beam: simply supported at both ends',
      'Span: 6 m',
      'Load: 5 kN/m down from 0 m to 6 m',
      'Elastic modulus E: 210 GPa',
      'Second moment of area I: 8500 cm⁴',
      'Positions are distances from the left support. Shear is positive where the forces to the left push up, and sagging moments are positive.',
      'Self-weight is not included. Shear deformation is ignored.',
    ].join('\n'),
  );
  await expect(page.locator(picture)).toBeVisible();
  await expect.poll(() => page.locator(picture).evaluate((el: HTMLImageElement) => el.naturalWidth)).toBe(720);
  const [download] = await Promise.all([page.waitForEvent('download'), page.getByText('Download diagrams (SVG)').click()]);
  expect(download.suggestedFilename()).toBe('beam-diagrams.svg');
  const svg = await readFile(await download.path(), 'utf8');
  for (const label of ['>4.72689 mm<', '>22.5 kN·m<', '>15 kN<', '>-15 kN<', '>5 kN/m<']) expect(svg).toContain(label);
});

// engineeringtoolbox.com (2026-12-24): W12x35, 100 in, 10000 lb at the center: 0.025 in, 5482 psi.
test('beam-deflection-calculator: deep link with every field', async ({ page }) => {
  const query = new URLSearchParams({
    support: 'simply-supported', span: '100 in', overhang: '0', loads: '10000 lb at 50 in', elastic_modulus: '29000 ksi',
    section: '285 in4', depth: '12.5 in', limit: 'L/360', position: 'midspan', units: 'imperial',
  });
  await page.goto(`${url}?${query}`);
  const result = page.locator(out);
  await expect(result).toContainText(/Largest deflection: 0\.0252\d* in down, at 4\.16667 ft/, { timeout: 15000 });
  await expect(result).toContainText(/Largest bending stress: 5482\.\d+ psi/);
  await expect(result).toContainText('Limit L/360 = 0.277778 in: met');
  await expect(result).toContainText('just to the left');
});

test('beam-deflection-calculator: the examples for the CLI and the link work', async ({ page }) => {
  await page.goto(url);
  await expect(page.locator('.tool-cli-code').first()).toHaveText(`gizza tool beam-deflection-calculator "6 m" 'loads=10 kN at 2 m; 5 kN/m'`);
  const link = (await page.locator('.tool-cli-code').filter({ hasText: /\/tools\/.*\?/ }).textContent()) ?? '';
  await page.goto(link.trim().slice(link.trim().indexOf('/tools/')));
  await expect(page.locator(out)).toContainText('Largest deflection: 7.49309 mm down', { timeout: 15000 });
  await expect(page.locator(out)).toContainText('At 2 m');
});

test('beam-deflection-calculator: example chips replace each other', async ({ page }) => {
  await page.goto(url);
  for (const [name, text] of [
    ['Uniform load', '4.72689 mm down'],
    ['Point and uniform load', '7.49309 mm down'],
    // beam-calculator.github.io: 10.71 mm.
    ['Cantilever, end load', '10.7143 mm down'],
    ['Fixed at both ends', '-64 kN·m, at 0 m and at 8 m'],
    ['Propped, triangular load', 'moment 10 kN·m counterclockwise'],
    // mathalino.com problem 403, mirrored: 24 and 56 kN.
    ['Overhang', 'Reaction at the right support: 56 kN up'],
    ['Wooden joist in feet', '1440 lb·ft, at 6 ft'],
  ]) {
    await page.getByRole('button', { name, exact: true }).click();
    await expect(page.locator(out)).toContainText(text, { timeout: 15000 });
    await expect(page.locator(picture)).toBeVisible();
  }
  await page.click('#tool-reset');
  await expect(page.locator(out)).toHaveText('');
  await expect(page.locator(picture)).toBeHidden();
});

test('beam-deflection-calculator: every support, several lines and unit systems', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-span', '6 m');
  await page.fill('#in-loads', '10 kN at 2 m\n5 kN/m');
  await expect(result).toContainText('Load: 5 kN/m down from 0 m to 6 m', { timeout: 15000 });
  await page.fill('#in-loads', '12 kN/m');
  // wL²/8, wL²/2, wL²/12 and wL²/8 with wL² = 432 kNm.
  for (const [support, text] of [
    ['cantilever', 'Largest hogging moment: -216 kN·m, at 0 m'],
    ['fixed-fixed', 'Largest hogging moment: -36 kN·m, at 0 m and at 6 m'],
    ['propped-cantilever', 'Largest hogging moment: -54 kN·m, at 0 m'],
    ['simply-supported', 'Largest sagging moment: 54 kN·m, at 3 m'],
  ]) {
    await page.selectOption('#in-support', support);
    await expect(result).toContainText(text);
  }
  await page.selectOption('#in-units', 'imperial');
  await expect(result).toContainText('Span: 19.685 ft (6 m)');
  await page.selectOption('#in-units', 'metric');
  await expect(result).toContainText('Span: 6 m');
});

test('beam-deflection-calculator: two readings are refused or named', async ({ page }) => {
  await page.goto(`${url}?span=6+m&loads=10+kN+at+2+m`);
  const result = page.locator(out);
  await expect(result).toContainText('Largest sagging moment: 13.3333 kN·m', { timeout: 15000 });
  for (const [field, input, text, shown] of [
    ['loads', '1,500 N at 2 m', '1500 or 1.500', false],
    ['loads', '-10 kN at 2 m', 'down or up', false],
    ['loads', '10', 'Write 10 kN for a point load', false],
    ['loads', 'uniform 10 kN', 'If it is the total', false],
    ['loads', '5 t at 2 m', 'tons differ', false],
    ['loads', '10 kN é😀 at 2 m', 'cannot be read', false],
    ['loads', '12,5 kN at 2 m', 'was read as 12.5', true],
    ['loads', '10 kN', 'put at midspan', true],
    ['span', '6000', 'write 6000 mm', false],
    ['span', '60', '60 was read as 60 m', true],
    ['elastic_modulus', '200', '200 GPa, 200 MPa or 200 ksi', false],
    ['elastic_modulus', 'steel', 'Eurocode 3 uses 210 GPa', true],
    ['section', '8196', '8196 cm4, 8196 mm4 or 8196 in4', false],
    ['section', '2 x 10 in', '1.5 x 9.25 in', true],
  ] as const) {
    await page.fill(`#in-${field}`, input);
    await expect(result).toContainText(text, { timeout: 15000 });
    await expect(page.locator(picture)).toBeVisible({ visible: shown });
  }
});

test('beam-deflection-calculator: limits', async ({ page }) => {
  await page.goto(`${url}?span=6+m&loads=10+kN+at+2+m`);
  const result = page.locator(out);
  await expect(result).toContainText('13.3333 kN·m', { timeout: 15000 });
  await page.fill('#in-loads', Array(20).fill('1 kN at 3 m').join('\n'));
  // 20 kN at midspan of 6 m: PL/4.
  await expect(result).toContainText('Largest sagging moment: 30 kN·m, at 3 m');
  await page.fill('#in-loads', Array(21).fill('1 kN at 3 m').join('\n'));
  await expect(result).toContainText('at most 20 loads; these are 21');
  await fillLarge(page, '#in-loads', '1 kN at 3 m;'.repeat(20_000));
  await expect(result).toContainText('longer than 1000 characters');
  await page.fill('#in-loads', '1 kN');
  await page.fill('#in-span', '1000 m');
  await expect(result).toContainText('Largest sagging moment: 250 kN·m, at 500 m');
  await page.fill('#in-span', '1000.1 m');
  await expect(result).toContainText('at most 1000 m');
});
