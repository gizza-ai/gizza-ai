import { test, expect, fillLarge } from './fixtures';

const url = '/tools/electron-configuration/';
const out = '#tool-output';
const picture = '.ec-picture img';

// Electrons in the drawing, counted in the SVG itself.
async function dots(page: import('@playwright/test').Page): Promise<number> {
  const src = (await page.locator(picture).getAttribute('src')) ?? '';
  return (decodeURIComponent(src).match(/class="electron"/g) ?? []).length;
}

// NIST Atomic Spectra Database, Fe I: [Ar].3d6.4s2, ground level 5D4 (4 unpaired electrons)
test('electron-configuration: exact result text and drawing', async ({ page }) => {
  await page.goto(url);
  await expect(page.locator('.ec-picture')).toBeHidden();
  await page.fill('#in-element', 'Fe');
  await expect(page.locator(out)).toContainText('[Ar] 3d⁶ 4s²', { timeout: 15000 });
  expect(await page.locator(out).textContent()).toBe(
    [
      'Iron atom (Fe)',
      'Atomic number 26, 26 electrons',
      '',
      'Shorthand: [Ar] 3d⁶ 4s²',
      'Full: 1s² 2s² 2p⁶ 3s² 3p⁶ 3d⁶ 4s²',
      '',
      'Shells: 2, 8, 14, 2',
      'K  2 ●●',
      'L  8 ●●●●●●●●',
      'M 14 ●●●●●●●●●●●●●●',
      'N  2 ●●',
      '',
      'Orbitals:',
      '3d [↑↓][↑ ][↑ ][↑ ][↑ ]',
      '4s [↑↓]',
      '',
      'Unpaired electrons: 4 (paramagnetic)',
    ].join('\n'),
  );
  await expect(page.locator(picture)).toHaveAttribute('alt', 'Shell diagram of Fe: 2, 8, 14, 2 electrons');
  expect(await dots(page)).toBe(26);
  // The picture really decodes
  expect(await page.locator(picture).evaluate((el: HTMLImageElement) => el.decode().then(() => el.naturalWidth))).toBeGreaterThan(100);
  await expect(page.locator('.ec-picture a')).toHaveAttribute('download', 'Fe-shells.svg');
});

test('electron-configuration: deep link with charge and filling order', async ({ page }) => {
  await page.goto(`${url}?element=V&charge=${encodeURIComponent('+')}&order=filling`);
  // NIST, V II: [Ar].3d4; the textbook rule gives 3d3 4s1
  await expect(page.locator(out)).toContainText('Shorthand: [Ar] 3d⁴', { timeout: 15000 });
  await expect(page.locator(out)).toContainText('would give [Ar] 3d³ 4s¹. NIST lists');
  await page.fill('#in-charge', '');
  await expect(page.locator(out)).toContainText('Shorthand: [Ar] 4s² 3d³');
  await page.selectOption('#in-order', 'shell');
  await expect(page.locator(out)).toContainText('Shorthand: [Ar] 3d³ 4s²');
});

test('electron-configuration: example chips replace each other', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [chip, text, electrons] of [
    ['Oxide ion', 'Shorthand: [Ne]', 10],
    ['Chromium, an exception', 'Shorthand: [Ar] 4s¹ 3d⁵', 24],
    ['Iron(III) ion', 'Shorthand: [Ar] 3d⁵', 23],
    ['Uranium', 'Shorthand: [Rn] 5f³ 6d¹ 7s²', 92],
    ['Iron', 'Shorthand: [Ar] 3d⁶ 4s²', 26],
  ] as const) {
    await page.getByRole('button', { name: chip, exact: true }).click();
    await expect(result).toContainText(text, { timeout: 15000 });
    expect(await dots(page)).toBe(electrons);
  }
});

test('electron-configuration: unclear input is explained', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [element, message] of [
    ['O2-', 'not as the molecular ion O2^-'],
    ['C-14', 'mass number: carbon-14'],
    ['H-1', 'For the ion write H^-'],
    ['CO', 'For cobalt write Co'],
    ['Fe II', 'write Fe(II) or Fe^2+'],
    ['Fe3', 'has no sign'],
    ['26+', 'put a space between them'],
    ['NaCl', 'not a single atom'],
    ['phosphorous', 'Did you mean phosphorus'],
    ['119', 'Known elements have 1 to 118'],
    ['é😀', 'is not an element'],
    ['Hg2 2+', 'not a single atom'],
    ['1e2', '"1e2" is not an element'],
    ['Fe(XXVII)', 'iron has only 26 electrons'],
    ['Fe(-II)', 'Fe²⁻ is not supported'],
  ]) {
    await page.fill('#in-element', element);
    await expect(result).toContainText(message, { timeout: 15000 });
  }
  await expect(page.locator('.ec-picture')).toBeHidden();
  await page.fill('#in-element', 'H+');
  await expect(result).toContainText('bare nucleus');
  await expect(page.locator('.ec-picture')).toBeHidden();
  await page.fill('#in-element', 'Fe3+');
  await page.fill('#in-charge', '2+');
  await expect(result).toContainText('Remove one of them');
});

// Nd3+ 4f3: Wikipedia "Lanthanide" and NIST. Ce 1G4: NIST, Ce I ground level.
// N- is unbound and Hf- is 5d2 6s2 6p: J. Phys. Chem. Ref. Data 51, 021502 (2022), Table 3.
test('electron-configuration: notes appear only where they are true', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [element, shorthand, note] of [
    ['Nd3+', '[Xe] 4f³', null],
    ['Ce', '[Xe] 4f¹ 5d¹ 6s²', 'The ground term of Ce is ¹G'],
    ['N-', '[He] 2s² 2p⁴', 'N⁻ is not a stable ion'],
    ['Hf-', '[Xe] 4f¹⁴ 5d² 6s² 6p¹', 'the filling order alone would give [Xe] 4f¹⁴ 5d³ 6s²'],
    ['Fe-56 3+', '[Ar] 3d⁵', 'mass number: iron-56'],
    ['natrium', '[Ne] 3s¹', null],
  ] as const) {
    await page.fill('#in-element', element);
    await expect(result).toContainText(`Shorthand: ${shorthand}\n`, { timeout: 15000 });
    if (note) await expect(result).toContainText(note);
    else await expect(result).not.toContainText('Note:');
  }
});

test('electron-configuration: size limit', async ({ page }) => {
  await page.goto(url);
  await fillLarge(page, '#in-element', 'x'.repeat(200_000));
  await expect(page.locator(out)).toContainText('longer than 60 characters', { timeout: 15000 });
});
