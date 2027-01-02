import { test, expect, fillLarge, readResult } from './fixtures';
import type { Page } from '@playwright/test';
import { readFileSync } from 'node:fs';
import path from 'node:path';

const url = '/tools/datamatrix-generator/';
const output = (page: Page) => page.locator('#tool-output');
const image = (page: Page) => page.locator('#tool-output-media');

/** Reads the modules back from the drawn image: rows as hex, filled with zeros on the right. */
async function modules(page: Page, quiet: number, px: number): Promise<string> {
  await expect(image(page)).toBeVisible();
  return page.evaluate(
    async ([quiet, px]) => {
      const img = new Image();
      img.src = (document.getElementById('tool-output-media') as HTMLImageElement).src;
      await img.decode();
      const c = document.createElement('canvas');
      c.width = img.naturalWidth;
      c.height = img.naturalHeight;
      const ctx = c.getContext('2d')!;
      ctx.drawImage(img, 0, 0);
      const cols = c.width / px - 2 * quiet;
      const rows = c.height / px - 2 * quiet;
      const out: string[] = [];
      for (let y = 0; y < rows; y++) {
        let bits = '';
        for (let x = 0; x < cols; x++) {
          const at = (v: number) => (v + quiet + 0.5) * px;
          bits += ctx.getImageData(at(x), at(y), 1, 1).data[0] < 128 ? '1' : '0';
        }
        bits = bits.padEnd(Math.ceil(cols / 4) * 4, '0');
        out.push(bits.replace(/.{4}/g, (n) => parseInt(n, 2).toString(16).toUpperCase()));
      }
      return out.join(' ');
    },
    [quiet, px],
  );
}

// Zint 2.15.0: zint -b 71 -d 123456 --dump (the example of ISO/IEC 16022).
const ISO_EXAMPLE = 'AA8 CB4 C10 C74 C20 83C EC0 F64 9D0 FFC';
// Zint 2.15.0: zint -b 71 --gs1 --gs1parens -d '...' --dump
const GS1 = '(01)03453120000011(17)191125(10)ABCD1234(21)10';
const GS1_MODULES =
  'AAAAA8 D6D00C 8BB518 B93144 E25790 95410C B265B8 95159C CAAB50 CCF944 9B7CC8 D8E0C4 B97700 AE3BFC ' +
  '82F408 C1B154 FD1640 CE7EEC 828918 914374 C62E58 FFFFFC';

test('datamatrix-generator draws the ISO example as SVG and PNG', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-data', '123456');
  await expect(output(page)).toContainText('10x10 modules');
  await expect(output(page)).toContainText('Encodation: ASCII (3 codewords)');
  await expect(output(page)).toContainText('all 3 data codewords used');
  expect(await modules(page, 2, 10)).toBe(ISO_EXAMPLE);
  const link = page.locator('#tool-output-download');
  await expect(link).toHaveAttribute('download', 'datamatrix.svg');
  expect((await readResult(page, await link.getAttribute('href'))).mime).toBe('image/svg+xml');

  await page.selectOption('#in-format', 'png');
  await page.fill('#in-module_size', '3');
  await page.fill('#in-quiet_zone', '1');
  await expect(output(page)).toContainText('Image: PNG, 36 x 36 pixels');
  await expect(link).toHaveAttribute('download', 'datamatrix.png');
  const png = await readResult(page, await link.getAttribute('href'));
  expect(png.mime).toBe('image/png');
  expect(png.bytes.subarray(1, 4).toString()).toBe('PNG');
  expect(await modules(page, 1, 3)).toBe(ISO_EXAMPLE);
});

test('datamatrix-generator deep link with GS1 data', async ({ page }) => {
  await page.goto(`${url}?input_type=gs1&data=${encodeURIComponent(GS1)}`);
  await expect(output(page)).toContainText('GS1 DataMatrix ECC 200, 22x22 modules');
  await expect(output(page)).toContainText('<FNC1>01034531200000111719112510ABCD1234<FNC1>2110');
  expect(await modules(page, 2, 10)).toBe(GS1_MODULES);
});

test('datamatrix-generator asks about brackets and names the size needed', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-data', GS1);
  await expect(output(page)).toHaveClass(/error/);
  await expect(output(page)).toContainText('the brackets can mean two things');
  await expect(image(page)).toBeHidden();
  await expect(page.locator('#tool-output-download')).toBeHidden();
  await page.selectOption('#in-input_type', 'gs1');
  await expect(output(page)).toContainText('GS1 DataMatrix');
  await expect(output(page)).not.toHaveClass(/error/);
  await expect(image(page)).toBeVisible();
  await page.selectOption('#in-size', '16x16');
  await expect(output(page)).toContainText('The smallest size that holds it is 22x22 or, as a rectangle, 16x36.');
});

test('datamatrix-generator examples, charset and colours', async ({ page }) => {
  await page.goto(url);
  await page.getByRole('button', { name: 'Serial number' }).click();
  await expect(output(page)).toContainText('Content: text, 13 characters, 13 bytes');
  await page.getByRole('button', { name: 'GS1 medicine pack' }).click();
  await expect(output(page)).toContainText('(10) ABC123');
  await page.getByRole('button', { name: 'Narrow label' }).click();
  await expect(output(page)).toContainText('8x32 modules');
  await page.getByRole('button', { name: 'Bytes' }).click();
  await expect(output(page)).toContainText('6 bytes from hex');
  await page.getByRole('button', { name: 'Accents' }).click();
  await expect(output(page)).toContainText('written as Latin-1');
  await page.selectOption('#in-charset', 'utf8_eci');
  await expect(output(page)).toContainText('UTF-8 with ECI 26');
  await page.fill('#in-light_color', 'transparent');
  await expect(output(page)).toContainText('the background is transparent');
  await page.fill('#in-light_color', 'pink');
  await expect(output(page)).toContainText('write it as #rgb or #rrggbb');
  await page.click('#tool-reset');
  await expect(output(page)).toHaveText('');
  await expect(image(page)).toBeHidden();
});

test('datamatrix-generator largest symbol and one digit more', async ({ page }) => {
  await page.goto(url);
  await fillLarge(page, '#in-data', '7'.repeat(3116));
  await expect(output(page)).toContainText('144x144 modules');
  await expect(output(page)).toContainText('all 1558 data codewords used');
  await fillLarge(page, '#in-data', '7'.repeat(3117));
  await expect(output(page)).toContainText('holds 3116 digits');
  await expect(image(page)).toBeHidden();
});

// The sizes are those of bwip-js 4.11.4, which refuses this text in 8x18 and chooses 132x132.
test('datamatrix-generator long mixed text: refused in 8x18, fits in the size the error names', async ({ page }) => {
  const text = readFileSync(path.join(__dirname, '../blocks/datamatrix-generator/core/testdata/mixed-1290.txt'), 'utf8');
  await page.goto(url);
  await fillLarge(page, '#in-data', text);
  await page.selectOption('#in-size', '8x18');
  await expect(output(page)).toHaveClass(/error/);
  await expect(output(page)).toContainText('The data does not fit in 8x18. The smallest size that holds it is 132x132.');
  await expect(image(page)).toBeHidden();
  await page.selectOption('#in-size', '132x132');
  await expect(output(page)).toContainText('132x132 modules');
  await expect(output(page)).not.toHaveClass(/error/);
  await expect(image(page)).toBeVisible();
});
