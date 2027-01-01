import { test, expect, fillLarge } from './fixtures';

const url = '/tools/rotation-matrix-generator/';
const out = '#tool-output';

// Rz(90°) applied to (1, 0, 0) gives (0, 1, 0): Wikipedia, "Rotation matrix". The quaternion is
// SciPy's from_euler('z', 90, degrees=True).as_quat().
test('rotation-matrix-generator: exact result for 90° about z', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await expect(result).toHaveText('');
  await page.fill('#in-angle', '90');
  await expect(result).toContainText('Rotation matrix R (2 × 2)', { timeout: 15000 });
  expect(await result.textContent()).toContain('Rotation matrix R (2 × 2)\n  0  -1\n  1   0\n');
  await page.fill('#in-axis', 'z');
  await page.fill('#in-point', '(1, 0, 0)');
  await expect(result).toContainText('Rotated point');
  expect(await result.textContent()).toBe(
    "Rotation matrix R (3 × 3)\n  0  -1  0\n  1   0  0\n  0   0  1\n\nRead as: 3D rotation by 90° about the z-axis (counterclockwise, seen\n  with the axis pointing at you)\nConvention: active (the point turns and the axes stay); right-handed\n  axes, column vectors, p' = R · p, positive angles are counterclockwise\nFormula: R = cos θ · I + (1 - cos θ) · u uᵀ + sin θ · [u]ₓ, where u is\n  the unit axis (Rodrigues)\n\nRotated point\n  (1, 0, 0) → (0, 1, 0)\n\nInverse = transpose of R\n   0  1  0\n  -1  0  0\n   0  0  1\n\nUnit quaternion\n  x = 0\n  y = 0\n  z = 0.7071067812\n  w = 0.7071067812  (w is the real part)\n\nAxis and angle of R\n  90° (1.5707963268 rad) about (0, 0, 1)",
  );
});

const ZYX = / +0\.9254165784 +0\.0180283112 +0\.3785223064\n +0\.1631759112 +0\.8825641193 +-0\.4409696105\n +-0\.3420201433 +0\.4698463104 +0\.8137976813/;

// SciPy 1.18.1, rounded to 10 decimals: from_euler 'ZYX' (above) and 'xyz', from_rotvec, and the
// transpose of a turn by 30°.
test('rotation-matrix-generator: SciPy values by link', async ({ page }) => {
  for (const [params, row, w] of [
    [{ angle: '10, 20, 30', sequence: 'ZYX' }, ZYX, 'w = '],
    [{ angle: '30, 20, 10', sequence: 'XYZ', frame: 'extrinsic' }, ZYX, 'w = '],
    [{ angle: '50', axis: '(1, 2, 3)' }, /0\.6683027804 +-0\.5631716262 +0\.4860134907/, 'w = 0.906307787'],
    [{ angle: '2pi/3', unit: 'radians', axis: '(1, 1, 1)' }, /0 +0 +1\n +1 +0 +0\n +0 +1 +0/, 'w = 0.5'],
    [{ angle: '30', convention: 'passive' }, /0\.8660254038 +0\.5\n +-0\.5 +0\.8660254038/, 'z = -0.2588190451'],
  ] as [Record<string, string>, RegExp, string][]) {
    await page.goto(`${url}?${new URLSearchParams(params)}`);
    const result = page.locator(out);
    await expect(result).toContainText(w, { timeout: 15000 });
    await expect(result).not.toHaveClass(/error/);
    expect(await result.textContent()).toMatch(row);
  }
});

test('rotation-matrix-generator: unclear input is refused or has a note', async ({ page }) => {
  await page.goto(`${url}?angle=90`);
  const result = page.locator(out);
  await expect(result).toContainText('2D rotation by 90°', { timeout: 15000 });
  for (const [value, message] of [
    ['1,500', '“Angle”: "1,500" could be 1500 or the decimal 1.500'],
    ['30, 45', 'has 2 values. Write 0 for an angle that is not used'],
    ['1/2pi', 'could mean two things'],
    ['90 cw', 'write a clockwise angle as a negative number'],
    ['é', 'is not a number this tool can read'],
  ]) {
    await page.fill('#in-angle', value);
    await expect(result).toContainText(message);
    await expect(result).toHaveClass(/error/);
  }
  for (const [value, message] of [
    ['1.5708', '1.5708 was read as degrees.'],
    ['1,5', '"1,5" was read as the decimal 1.5.'],
    ['pi/4', 'Angles with pi were read as radians'],
  ]) {
    await page.fill('#in-angle', value);
    await expect(result).toContainText(message);
    await expect(result).not.toHaveClass(/error/);
  }
  await page.fill('#in-axis', '0 0 0');
  await expect(result).toContainText('“Axis”: (0, 0, 0) has no direction');
  await page.fill('#in-axis', '3, 0, 4');
  await expect(result).toContainText('The axis has the length 5, not 1');
  await page.fill('#in-angle', '10, 20, 30');
  await expect(result).toContainText('“Angle” has three angles, but “Axis” is given too.');
  await fillLarge(page, '#in-angle', '9'.repeat(501));
  await expect(result).toContainText('at most 500 characters');
  await page.fill('#in-angle', '45');
  await page.fill('#in-axis', '');
  await page.fill('#in-decimals', '3');
  await expect(result).toContainText('0.707');
  await expect(result).not.toContainText('0.7071');
  await page.fill('#in-decimals', '13');
  await expect(result).toContainText('must be a whole number from 2 to 12');
});

// The page prints a link as an example; it must work as it is.
test('rotation-matrix-generator: the printed example link works', async ({ page }) => {
  await page.goto(url);
  const link = (await page.locator('pre').allTextContents()).find((t) => t.includes('/tools/rotation-matrix-generator/?'));
  await page.goto(link!.slice(link!.indexOf('/tools/')).trim());
  await expect(page.locator(out)).toContainText('(1, 0, 0) → (0, 1, 0)', { timeout: 15000 });
  await expect(page.locator(out)).not.toHaveClass(/error/);
});

test('rotation-matrix-generator: example chips and reset', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [label, text] of [
    ['2D, 30°', '√3/2'],
    ['90° about z', '(1, 0, 0) → (0, 1, 0)'],
    ['Axis (1, 1, 1) and 2π/3', '120° (2.0943951024 rad) about (0.5773502692, 0.5773502692, 0.5773502692)'],
    ['Yaw, pitch, roll', 'extrinsic XYZ with the angles 30°, 20°, 10°'],
    ['Direction cosine matrix', 'Point, in the rotated axes'],
  ]) {
    await page.getByRole('button', { name: label, exact: true }).click();
    await expect(result).toContainText(text, { timeout: 15000 });
    await expect(result).not.toHaveClass(/error/);
  }
  await page.click('#tool-reset');
  await expect(result).toHaveText('');
});
