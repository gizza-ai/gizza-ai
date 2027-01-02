import { test, expect } from './fixtures';

const url = '/tools/wavelength-convert/';
const out = '#tool-output';
const link = (params: Record<string, string>) => `${url}?${new URLSearchParams(params)}`;

// NIST CODATA: 1239.841984 eV nm, so 500 nm is 2.479684 eV.
test('wavelength-convert: exact result', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await expect(result).toHaveText('');
  await page.fill('#in-value', '500 nm');
  await expect(result).toContainText('visible light (green)', { timeout: 15000 });
  expect(await result.textContent()).toBe(
    [
      '500 nm in vacuum is 599.5849 THz, 2.479684 eV per photon: visible light (green).',
      '',
      'Wavelength in vacuum  500 nm = 5e-7 m',
      'Frequency             599.5849 THz = 5.995849e14 Hz',
      'Photon energy         2.479684 eV = 3.972892e-19 J',
      'Energy per mole       239.2531 kJ/mol = 57.18287 kcal/mol',
      'Wavenumber (1/λ)      20000 cm^-1 = 2000000 m^-1',
      'Region                visible light (green)',
      '',
      'Region names: ISO 21348:2007, by wavelength in vacuum.',
    ].join('\n'),
  );
});

// The hydrogen line: 1420.405751768 MHz, 21.106114054160 cm, 5.8743261841116 µeV.
test('wavelength-convert: deep link', async ({ page }) => {
  await page.goto(link({ value: '1420.405751768 MHz', wave: 'light' }));
  await expect(page.locator(out)).toContainText('1420.405751768 MHz is 21.10611 cm in vacuum, 5.874326 µeV per photon', { timeout: 15000 });
});

// A helium-neon laser: 632.991058 nm in vacuum, 632.81644 nm in air with n = 1.00027593.
test('wavelength-convert: in a medium', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await expect(page.locator('#in-wavelength_in')).toBeHidden();
  await page.fill('#in-value', '632.991058 nm');
  await page.fill('#in-refractive_index', '1.00027593');
  await expect(page.locator('#in-wavelength_in')).toBeVisible({ timeout: 15000 });
  await expect(result).toContainText(/Wavelength in medium +632\.8164 nm/);
  await expect(result).toContainText(/Frequency +473\.6125 THz/);
  await page.selectOption('#in-wavelength_in', 'medium');
  await page.fill('#in-value', '632.81644 nm');
  await expect(result).toContainText(/Wavelength in vacuum +632\.9911 nm/);
  await expect(result).toContainText(/Frequency +473\.6125 THz/);
  await page.fill('#in-refractive_index', '0.66');
  await expect(result).toContainText('velocity factor of a cable, enter 1/0.66 = 1.5152');
  await expect(result).toHaveClass(/error/);
});

// Speed at 30 °C: 349.02 m/s in the table of Wikipedia, "Speed of sound".
test('wavelength-convert: sound', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-value', '500 nm');
  await page.selectOption('#in-wave', 'sound');
  await expect(result).toHaveText('');
  await expect(page.locator('#in-refractive_index')).toBeHidden();
  await expect(page.locator('#in-air_temperature')).toBeVisible();
  await page.fill('#in-value', '440 Hz');
  await expect(result).toContainText('sound at 343.2 m/s: the wavelength is 78 cm.', { timeout: 15000 });
  await expect(result).toContainText('Enter Speed of sound for other materials');
  await page.fill('#in-air_temperature', '86 °F');
  await expect(result).toContainText('349 m/s (dry air at 30 °C)');
  await expect(result).not.toContainText('Please check');
  await page.fill('#in-value', '2 eV');
  await expect(result).toContainText('sound has no photons');
  await expect(result).toHaveClass(/error/);
  // The value for light comes back.
  await page.selectOption('#in-wave', 'light');
  await expect(page.locator('#in-value')).toHaveValue('500 nm');
  await expect(page.locator('#in-air_temperature')).toBeHidden();
  await expect(result).toContainText('599.5849 THz');
});

test('wavelength-convert: two readings are refused or named', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [value, message] of [
    ['500', 'which unit does 500 have'],
    ['5 mhz', 'could be mHz or MHz'],
    ['500 NM', 'NM can be nautical miles'],
    ['5x1014 Hz', 'is not clear'],
    ['200 kJ', 'Write kJ/mol'],
    ['0 nm', 'must be above 0'],
    ['1e40 Hz', 'outside the limits'],
  ]) {
    await page.fill('#in-value', value);
    await expect(result).toContainText(message, { timeout: 15000 });
    await expect(result).toHaveClass(/error/);
  }
  for (const [value, message] of [
    ['1,500 nm', '1,500 was read as 1500, with a thousands comma'],
    ['1.550 nm', 'not as 1550'],
    ['5 mHz', 'mHz was read as millihertz'],
    ['440 Hz', 'choose sound in "Type of wave"'],
  ]) {
    await page.fill('#in-value', value);
    await expect(result).toContainText(message);
    await expect(result).not.toHaveClass(/error/);
  }
});

test('wavelength-convert: every kind of unit', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const value of ['0.5 µm', '5000 Å', '5e-7 m', '5 × 10⁻⁷ m', '599.584916 THz', '2.47968396866 eV', '3.97289171e-19 J', '239.253131 kJ/mol', '20000 cm⁻¹', '20000 1/cm']) {
    await page.fill('#in-value', value);
    await expect(result).toContainText(value.split(' ')[0] === '5' ? '5e-7 m in vacuum' : value.split(' ')[0]);
    await expect(result).toContainText(/Wavelength in vacuum +500 nm = 5e-7 m/, { timeout: 15000 });
    await expect(result).toContainText(/Photon energy +2\.479684 eV/);
  }
});

test('wavelength-convert: example chips', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [label, text] of [
    ['500 nm light', '599.5849 THz'],
    ['2.5 eV photon', '495.9368 nm in vacuum'],
    ['Red laser in water', '475.2252 nm in the medium'],
    ['FM radio, 100 MHz', '2.997925 m in vacuum'],
    ['440 Hz sound at 20 °C', 'the wavelength is 78 cm'],
    ['5 MHz ultrasound', 'the wavelength is 308 µm'],
  ]) {
    await page.getByRole('button', { name: label }).click();
    await expect(result).toContainText(text, { timeout: 15000 });
    await expect(result).not.toHaveClass(/error/);
    await expect(result).not.toContainText('Please check');
  }
});

// The sample link that the page itself shows, with every field filled in.
test('wavelength-convert: documented link', async ({ page }) => {
  await page.goto(`${url}?value=500%20nm&wave=light&refractive_index=1.333&wavelength_in=vacuum&sound_speed=1540%20m%2Fs&air_temperature=20%20%C2%B0C`);
  const result = page.locator(out);
  await expect(result).toContainText('500 nm in vacuum is 375.0938 nm in the medium', { timeout: 15000 });
  await expect(result).toContainText('Speed of sound was not used, because it is only for sound.');
  await expect(result).not.toHaveClass(/error/);
});
