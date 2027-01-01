import { test, expect } from './fixtures';

const URL = '/tools/color-mixer/';

/** What the browser itself makes of a CSS color, as sRGB bytes. */
const painted = (css: string) => {
  const probe = document.createElement('div');
  probe.style.color = css;
  document.body.append(probe);
  const value = getComputedStyle(probe).color;
  probe.remove();
  const ctx = document.createElement('canvas').getContext('2d')!;
  ctx.fillStyle = value;
  ctx.fillRect(0, 0, 1, 1);
  return [...ctx.getImageData(0, 0, 1, 1).data];
};

test('color-mixer: default mix, codes and swatch', async ({ page }) => {
  await page.goto(URL);
  const out = page.locator('#tool-output');
  await expect(out).toContainText('color-mix(in oklab, #3498db 50%, #e74c3c 50%)', { timeout: 15000 });
  const text = (await out.textContent()) ?? '';
  const hex = text.match(/^HEX {4}(#[0-9a-f]{6})\n/)![1];
  const want = await page.evaluate(painted, 'color-mix(in oklab, #3498db 50%, #e74c3c 50%)');
  const got = [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16));
  got.forEach((v, i) => expect(Math.abs(v - want[i])).toBeLessThanOrEqual(1));
  await expect(page.locator('#mixer-mix')).toHaveAttribute('aria-label', `Mixed color ${hex}`);
  await expect(page.locator('#mixer-colors input')).toHaveCount(2);
});

test('color-mixer: every space agrees with color-mix() in the browser', async ({ page }) => {
  await page.goto(`${URL}?colors=${encodeURIComponent('#3498db 30%, rgb(231 200 60 / 0.8) 70%')}&space=srgb`);
  const out = page.locator('#tool-output');
  for (const space of ['srgb', 'srgb-linear', 'lab', 'lch', 'oklab', 'oklch', 'hsl', 'hwb']) {
    await page.selectOption('#in-space', space);
    await expect(out).toContainText(`color-mix(in ${space}, `, { timeout: 15000 });
    const text = (await out.textContent()) ?? '';
    const [rgb, exact, css] = ['RGB', 'OKLCH', 'CSS'].map((k) => text.match(new RegExp(`^${k} +(.*)$`, 'm'))![1]);
    const [a, b, c] = await page.evaluate(`[${JSON.stringify([rgb, exact, css])}][0].map(${painted.toString()})`) as number[][];
    if (!text.includes('outside of sRGB')) a.forEach((v, i) => expect(Math.abs(v - c[i]), `${space} rgb`).toBeLessThanOrEqual(2));
    b.forEach((v, i) => expect(Math.abs(v - c[i]), `${space} oklch`).toBeLessThanOrEqual(2));
  }
});

test('color-mixer: link, parts, three colors and notes', async ({ page }) => {
  await page.goto(`${URL}?colors=red%202,blue%201&space=srgb`);
  const out = page.locator('#tool-output');
  await expect(out).toContainText('HEX    #aa0055', { timeout: 15000 });
  await expect(out).toContainText('read as parts of 3: red 66.67%, blue 33.33%');
  await page.fill('#in-colors', 'red\nlime\nblue');
  // The average of three channels: 255 / 3 = 85.
  await expect(out).toContainText('HEX    #555555');
  await expect(out).toContainText('color-mix(in srgb, color-mix(in srgb, red, lime), blue 33.333333%)');
  await page.fill('#in-colors', 'red 30%, blue 30%');
  await expect(out).toContainText('HEX    #80008099');
  await expect(out).toContainText('alpha is multiplied by 0.6');
});

test('color-mixer: steps, color pickers and adding a color', async ({ page }) => {
  await page.goto(`${URL}?colors=white%0Ablack&space=srgb&steps=5`);
  const steps = page.locator('#mixer-steps button');
  await expect(steps).toHaveCount(5, { timeout: 15000 });
  await expect(steps.nth(1)).toHaveAttribute('title', '25%: copy #bfbfbf');
  await steps.nth(1).click();
  await expect(page.locator('#mixer-status')).toContainText('#bfbfbf');

  await page.locator('#mixer-colors input').nth(1).evaluate((el: HTMLInputElement) => {
    el.value = '#ff0000';
    el.dispatchEvent(new Event('change', { bubbles: true }));
  });
  await expect(page.locator('#in-colors')).toHaveValue('white\n#ff0000');
  await expect(page.locator('#tool-output')).toContainText('HEX    #ff8080');

  await page.fill('#in-steps', '0');
  await expect(page.locator('#mixer-steps')).toBeHidden();
  await page.click('#mixer-add');
  await expect(page.locator('#in-colors')).toHaveValue('white\n#ff0000\n#ffffff');
  await expect(page.locator('#mixer-colors input')).toHaveCount(3);
});

test('color-mixer: gamut mapping, examples and wrong input', async ({ page }) => {
  await page.goto(URL);
  const out = page.locator('#tool-output');
  await page.getByRole('button', { name: '7 steps in OKLCH' }).click();
  await expect(page.locator('#mixer-steps button')).toHaveCount(7, { timeout: 15000 });
  await page.fill('#in-steps', '');
  await page.fill('#in-colors', 'oklch(60% 0.2 230), white 0%');
  // color.js 0.7.1, toGamut({ space: 'srgb', method: 'css' })
  await expect(out).toContainText('HEX    #008ec4');
  await expect(out).toContainText('outside of sRGB');
  for (const [input, message] of [
    ['red', 'Give at least two colors'],
    ['light blue, red', 'as one word, lightblue'],
    ['red 33,3%, blue', 'decimals need a point'],
    ['röd, 😀', 'is not a color'],
  ]) {
    await page.fill('#in-colors', input);
    await expect(out).toContainText(message);
    await expect(page.locator('#mixer-panel')).toBeHidden();
  }
  await page.fill('#in-colors', 'red, blue');
  await page.fill('#in-steps', '33');
  await expect(out).toContainText('from 2 to 32');
});
