// Everyday use of the tool pages: the launcher, what the browser remembers,
// passing results on, several files at once, and offline.
import { expect, test, type Page } from '@playwright/test';
import { execFileSync } from 'node:child_process';
import { existsSync, readFileSync } from 'node:fs';
import { join } from 'node:path';

const RED = join(__dirname, 'fixtures/red-2x2.png');
const png = readFileSync(RED);
const image = (name: string) => ({ name, mimeType: 'image/png', buffer: png });

const built = (slug: string) =>
  existsSync(join(__dirname, '../pkg/tools', slug, 'index.html'));

async function search(page: Page, text: string) {
  await page.keyboard.press('Control+k');
  await page.getByRole('combobox', { name: 'Find a tool' }).fill(text);
}

test('Ctrl+K finds a tool by its everyday name and opens it from the keyboard', async ({ page }) => {
  await page.goto('/tools/word-count/');
  await search(page, 'format json');
  await expect(page.getByRole('option').first()).toContainText('JSON Beautifier');
  await page.keyboard.press('Enter');
  await expect(page).toHaveURL(/\/tools\/json-beautify\/$/);
});

test('the launcher shows pinned and recent tools, and says when nothing matches', async ({ page }) => {
  await page.goto('/tools/calculator/');
  await page.goto('/tools/word-count/');
  await page.getByRole('button', { name: 'Pin this tool' }).click();
  await expect(page.locator('#tool-pin')).toHaveAttribute('aria-pressed', 'true');
  await page.reload();
  await expect(page.locator('#tool-pin')).toHaveText('Pinned');
  await page.keyboard.press('Control+k');
  const dialog = page.getByRole('dialog', { name: 'Find a tool' });
  await expect(dialog.locator('.launcher-section').nth(0)).toHaveText('Pinned');
  await expect(dialog.getByRole('option').nth(0)).toContainText('Word Counter');
  await expect(dialog.locator('.launcher-section').nth(1)).toHaveText('Recent');
  await expect(dialog.getByRole('option').nth(1)).toContainText('Calculator');
  await dialog.getByRole('combobox').fill('zzzqqq');
  await expect(dialog.getByText('No tools match')).toBeVisible();
  await page.keyboard.press('Escape');
  await expect(dialog).toHaveCount(0);
});

test('settings are remembered, what was typed is not', async ({ page }) => {
  await page.goto('/tools/hash-text/');
  await page.locator('#in-text').fill('my secret');
  await page.locator('#in-algorithm').selectOption('sha512');
  await page.reload();
  await expect(page.locator('#in-algorithm')).toHaveValue('sha512');
  await expect(page.locator('#in-text')).toHaveValue('');
  const stored = await page.evaluate(() => JSON.stringify({ ...localStorage }));
  expect(stored).not.toContain('my secret');
  await page.locator('#tool-reset').click();
  await page.reload();
  await expect(page.locator('#in-algorithm')).toHaveValue('sha256');
});

test('a link wins over a remembered setting', async ({ page }) => {
  await page.goto('/tools/hash-text/');
  await page.locator('#in-algorithm').selectOption('sha512');
  await page.goto('/tools/hash-text/?algorithm=md5&text=a');
  await expect(page.locator('#in-algorithm')).toHaveValue('md5');
});

test('a result goes to another tool without appearing in any URL, and the steps can be saved and rerun', async ({ page }) => {
  const urls: string[] = [];
  page.on('request', (r) => urls.push(r.url()));
  await page.goto('/tools/json-beautify/');
  await expect(page.locator('#tool-send')).toBeHidden();
  await page.locator('#in-json').fill('{"hush":1}');
  await expect(page.locator('#tool-output')).toContainText('"hush": 1');
  await page.locator('#tool-send').click();
  await page.getByRole('combobox', { name: 'Send result to' }).fill('text hash');
  await page.getByRole('option').first().click();
  await expect(page).toHaveURL(/\/tools\/hash-text\/$/);
  await expect(page.locator('#in-text')).toHaveValue('{\n  "hush": 1\n}');
  await expect(page.locator('#tool-output')).toContainText(/[0-9a-f]{64}/);
  expect(urls.filter((u) => u.includes('hush'))).toEqual([]);

  await page.locator('#in-algorithm').selectOption('md5');
  await page.getByPlaceholder('Name these steps').fill('Tidy and hash');
  await page.getByRole('button', { name: 'Save recipe' }).click();
  await expect(page.getByText('Saved "Tidy and hash"')).toBeVisible();

  await page.keyboard.press('Control+k');
  await page.getByRole('option', { name: /Tidy and hash/ }).click();
  await expect(page).toHaveURL(/\/tools\/json-beautify\/$/);
  await expect(page.getByText('Tidy and hash: step 1 of 2')).toBeVisible();
  await page.locator('#in-json').fill('{"a":2}');
  await page.locator('#tool-recipe-next').click();
  await expect(page.locator('#in-algorithm')).toHaveValue('md5');
  await expect(page.locator('#tool-output')).toContainText(/\b[0-9a-f]{32}\b/);

  await page.reload(); // the content was handed over once
  await expect(page.locator('#in-text')).toHaveValue('');
});

test('file tools are offered only tools that take the file', async ({ page }) => {
  test.skip(!built('image-drop-shadow'), 'needs the image-drop-shadow page');
  await page.goto('/tools/image-drop-shadow/');
  await page.locator('input[type=file]').setInputFiles(image('one.png'));
  await expect(page.locator('#tool-output-media')).toBeVisible();
  await page.locator('#tool-send').click();
  const dialog = page.getByRole('dialog', { name: 'Send result to' });
  await dialog.getByRole('combobox').fill('json');
  await expect(dialog.getByText('No tools match')).toBeVisible();
  await dialog.getByRole('combobox').fill('resize image');
  await dialog.getByRole('option').first().click();
  await expect(page).toHaveURL(/resize/);
  await expect
    .poll(() => page.locator('input[type=file]').evaluate((i: HTMLInputElement) => i.files!.length))
    .toBe(1);
  await page.locator('#in-width').fill('8'); // resizing waits for a size
  await expect(page.locator('#tool-output-media')).toBeVisible();
});

// Holds one of the page's own files back until release() is called, as a slow
// connection would.
async function hold(page: Page, glob: string) {
  let release = () => {};
  const gate = new Promise<void>((r) => (release = r));
  let reached = () => {};
  const waiting = new Promise<void>((r) => (reached = r));
  await page.route(glob, async (route) => {
    reached();
    await gate;
    await route.continue();
  });
  return { release, waiting };
}

test('a file chosen before the page has finished loading still runs', async ({ page }) => {
  test.skip(!built('image-drop-shadow'), 'needs the image-drop-shadow page');
  const slow = await hold(page, '**/_runtime/tool-batch.js');
  await page.goto('/tools/image-drop-shadow/', { waitUntil: 'commit' });
  await slow.waiting;
  await page.locator('input[type=file]').setInputFiles(image('early.png'));
  slow.release();
  await expect(page.locator('#tool-output-media')).toBeVisible();
});

test('a page with its own script also runs a file chosen early', async ({ page }) => {
  test.skip(!built('red-eye-checker'), 'needs the red-eye-checker page');
  const slow = await hold(page, '**/red-eye-checker/custom.js');
  await page.goto('/tools/red-eye-checker/', { waitUntil: 'commit' });
  await slow.waiting;
  await page.locator('input[type=file]').setInputFiles(image('early.png'));
  slow.release();
  await expect(page.locator('#tool-output')).not.toHaveText(/^(Reading photo…)?$/);
});

test('several files run with the same settings and download as one zip', async ({ page }) => {
  test.skip(!built('image-drop-shadow'), 'needs the image-drop-shadow page');
  await page.goto('/tools/image-drop-shadow/');
  await page.locator('input[type=file]').setInputFiles([
    image('a.png'), image('b.png'), { name: 'broken.png', mimeType: 'image/png', buffer: Buffer.from('nope') },
  ]);
  await page.getByRole('button', { name: 'Run on 3 files' }).click();
  await expect(page.getByText('Finished 2 of 3. 1 failed.')).toBeVisible();
  const [download] = await Promise.all([
    page.waitForEvent('download'),
    page.getByRole('button', { name: 'Download all as a zip' }).click(),
  ]);
  expect(download.suggestedFilename()).toBe('image-drop-shadow.zip');
  const names = execFileSync('python3', ['-c', 'import zipfile,sys;z=zipfile.ZipFile(sys.argv[1]);assert z.testzip() is None;print(",".join(z.namelist()))', await download.path()]);
  expect(String(names).trim()).toBe('a.png,b.png');
  await page.locator('input[type=file]').setInputFiles(image('a.png'));
  await expect(page.locator('.tool-batch')).toBeHidden();
  await expect(page.locator('#tool-output-media')).toBeVisible();
});

test('the copied link has the settings but not the content', async ({ page, context }) => {
  await context.grantPermissions(['clipboard-read', 'clipboard-write']);
  await page.goto('/tools/hash-text/');
  await page.locator('#in-text').fill('private');
  await page.locator('#in-algorithm').selectOption('md5');
  await page.locator('#tool-copy-link').click();
  await expect(page.getByText('Link copied')).toBeVisible();
  expect(await page.evaluate(() => navigator.clipboard.readText())).toMatch(/\/tools\/hash-text\/\?algorithm=md5$/);
});

test('phone width: nothing scrolls sideways, with the launcher open too', async ({ page }) => {
  await page.setViewportSize({ width: 360, height: 700 });
  await page.goto('/tools/json-beautify/');
  await page.locator('#in-json').fill('{"a":1}');
  const wide = () => page.evaluate(() => document.documentElement.scrollWidth - innerWidth);
  expect(await wide()).toBeLessThanOrEqual(0);
  await search(page, 'json');
  await expect(page.getByRole('option').first()).toBeVisible();
  expect(await wide()).toBeLessThanOrEqual(0);
});

test('a tool opened once works offline; one never opened explains itself', async ({ browser }) => {
  const context = await browser.newContext({ serviceWorkers: 'allow', baseURL: test.info().project.use.baseURL ?? 'http://localhost:8001' });
  const page = await context.newPage();
  await page.goto('/tools/word-count/');
  await expect
    .poll(() => page.evaluate(async () => {
      const c = await caches.open('gizza-tools-v1');
      const keys = (await c.keys()).map((r) => new URL(r.url).pathname);
      return keys.includes('/tools/word-count/') && keys.some((k) => k.endsWith('.wasm')) && keys.includes('/tools/_runtime/tool.js');
    }))
    .toBe(true);
  await context.setOffline(true);
  await page.reload();
  await page.locator('#in-text').fill('one two three');
  await expect(page.locator('#tool-output')).toContainText('3');
  await page.goto('/tools/calculator/');
  await expect(page.getByRole('heading', { name: "You're offline" })).toBeVisible();
  await expect(page.getByRole('link', { name: 'word count' })).toBeVisible();
  await context.close();
});

test('a first visit is saved for offline use even when the engine arrives late', async ({ browser }) => {
  const context = await browser.newContext({ serviceWorkers: 'allow', baseURL: test.info().project.use.baseURL ?? 'http://localhost:8001' });
  const page = await context.newPage();
  const slow = await hold(page, '**/word-count/*.wasm');
  await page.goto('/tools/word-count/');
  await slow.waiting;
  const saved = (end: string) => page.evaluate(async (e) =>
    (await (await caches.open('gizza-tools-v1')).keys()).some((r) => new URL(r.url).pathname.endsWith(e)), end);
  await expect.poll(() => saved('/_runtime/tool.js')).toBe(true); // the page has sent its list
  slow.release();
  await expect.poll(() => saved('.wasm')).toBe(true);
  await context.close();
});

test('an example clicked early is used for the file chosen after it', async ({ page }) => {
  test.skip(!built('image-drop-shadow'), 'needs the image-drop-shadow page');
  const slow = await hold(page, '**/_runtime/tool-batch.js');
  await page.goto('/tools/image-drop-shadow/', { waitUntil: 'commit' });
  await slow.waiting;
  await page.getByRole('button', { name: 'Long cast shadow' }).click();
  await page.locator('input[type=file]').setInputFiles(image('early.png'));
  slow.release();
  await expect(page.locator('#in-offset_x')).toHaveValue('40');
  await expect(page.locator('#tool-output-media')).toBeVisible();
});

test('Reset works when clicked before the page is ready', async ({ page }) => {
  const slow = await hold(page, '**/hash-text/*.wasm');
  await page.goto('/tools/hash-text/', { waitUntil: 'commit' });
  await slow.waiting;
  await page.locator('#in-text').fill('gone after Reset');
  await page.locator('#tool-reset').click();
  slow.release();
  await expect(page.locator('#in-text')).toHaveValue('');
});

test('what is typed after an early Reset stays', async ({ page }) => {
  const slow = await hold(page, '**/hash-text/*.wasm');
  await page.goto('/tools/hash-text/', { waitUntil: 'commit' });
  await slow.waiting;
  await page.locator('#tool-reset').click();
  await page.locator('#in-text').fill('abc');
  slow.release();
  await expect(page.locator('#tool-output')).toContainText('ba7816bf');
  await expect(page.locator('#in-text')).toHaveValue('abc');
});

test('a link means its own settings, and "Copy link" keeps them', async ({ page, context }) => {
  await context.grantPermissions(['clipboard-read', 'clipboard-write']);
  await page.goto('/tools/hash-text/');
  await page.locator('#in-output_format').selectOption('base64');
  await page.goto('/tools/hash-text/');
  await expect(page.locator('#in-output_format')).toHaveValue('base64'); // remembered
  await page.goto('/tools/hash-text/?algorithm=sha512');
  await expect(page.locator('#in-output_format')).toHaveValue('hex'); // not mixed into a link
  await page.locator('#tool-copy-link').click();
  await expect(page.locator('.tool-next')).toContainText('Link copied');
  expect(await page.evaluate(() => navigator.clipboard.readText())).toContain('?algorithm=sha512');
});

test('content nobody collected is dropped by a later page', async ({ page }) => {
  await page.goto('/tools/hash-text/');
  const count = () => page.evaluate(async () => {
    const db: IDBDatabase = await new Promise((r) => { const q = indexedDB.open('gizza-handoff', 1); q.onsuccess = () => r(q.result); });
    const n: number = await new Promise((r) => { const q = db.transaction('items').objectStore('items').count(); q.onsuccess = () => r(q.result); });
    db.close();
    return n;
  });
  await page.evaluate(async () => {
    const m = await import('/tools/_runtime/tool-handoff.js' as string);
    const now = Date.now;
    Date.now = () => now() - 2 * 60 * 60 * 1000;
    await m.putHandoff({ text: 'old' });
  });
  expect(await count()).toBe(1);
  await page.goto('/tools/hash-text/');
  await expect.poll(count).toBe(0);
});
